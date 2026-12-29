//! One GGUF model in memory and the loop that lets it write.

use std::num::NonZeroU32;
use std::path::Path;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use llama_cpp_2::context::LlamaContext;
use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_backend::LlamaBackend;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::sampling::LlamaSampler;
use llama_cpp_2::token::LlamaToken;
use mail_kernel::model::Sampling;

use crate::utf8::Utf8Joiner;
use crate::{LlmError, cpu, logs};

/// Tokens per decoding step, and with that the longest wait of a cancelled call.
/// It is also `n_batch`: llama.cpp aborts the process at a larger batch.
const STEP: u32 = 128;

/// How far back the repeat penalty looks. Only the answer counts: a penalty on
/// the prompt would punish copying amounts and dates.
const PENALTY_WINDOW: i32 = 64;

/// Metal computes wrong numbers in the iOS simulator and reports no error.
const GPU_WORKS: bool = !cfg!(target_abi = "sim");

/// llama.cpp starts only once in a process, even after it was stopped, and
/// Android may run the main function of an app again in the same process.
static BACKEND: LazyLock<LlamaBackend> = LazyLock::new(|| {
    // Without it llama.cpp aborts at exit when a model is still in memory, and
    // macOS reports a crash. The "residency sets" it switches off keep memory
    // ready for the GPU between two requests, which brought no speed here.
    #[cfg(target_vendor = "apple")]
    // SAFETY: Apple's `setenv` and `getenv` take the same lock.
    unsafe {
        std::env::set_var("GGML_METAL_NO_RESIDENCY", "1");
    }
    let backend = LlamaBackend::builder()
        .with_void_logging(true)
        .init()
        .expect("nothing else starts llama.cpp");
    // SAFETY: the others wait for this value before they can call llama.cpp.
    unsafe { logs::capture() };
    backend
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadOptions {
    /// Without a usable GPU the model runs on the processor either way.
    pub gpu: bool,
    /// `None` picks a number that suits the processor.
    pub threads: Option<u32>,
    /// How many tokens the prompt and the answer may have together.
    pub context: u32,
}

impl Default for LoadOptions {
    fn default() -> LoadOptions {
        LoadOptions {
            gpu: true,
            threads: None,
            context: 2048,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generated {
    pub text: String,
    pub prompt_tokens: usize,
    pub generated_tokens: usize,
    pub first_text_ms: u64,
    pub total_ms: u64,
    /// The model ended the answer itself. Otherwise it is cut off, because
    /// `max_tokens` or the context was used up.
    pub finished: bool,
}

/// One model in memory. Loading takes about a second, so keep it for a series
/// of prompts and drop it afterwards.
///
/// Before the process ends, cancel a running [`Engine::generate`] and wait for
/// its thread. The exit handlers of llama.cpp free the GPU of a Mac, and an
/// answer that is still being written then crashes the process.
pub struct Engine {
    model: LlamaModel,
    threads: i32,
    context: NonZeroU32,
}

impl Engine {
    pub fn load(
        path: &Path,
        options: &LoadOptions,
        cancel: &AtomicBool,
    ) -> Result<Engine, LlmError> {
        go_on(cancel)?;
        if let Some(feature) = cpu::missing_feature() {
            return Err(LlmError::UnsupportedCpu(feature));
        }
        if !path.is_file() {
            return Err(LlmError::Load(format!("brak pliku {}", path.display())));
        }

        // The first time that an app on a Mac does this, the system compiles the
        // shaders of llama.cpp. That takes seconds, and nothing can cut it short.
        LazyLock::force(&BACKEND);
        go_on(cancel)?;

        let mut params = LlamaModelParams::default();
        if !(options.gpu && GPU_WORKS) {
            // Zero layers alone would leave the GPU in use for large matrices.
            params = params
                .with_devices(&BACKEND, &[])
                .map_err(|error| LlmError::Load(error.to_string()))?
                .with_n_gpu_layers(0);
        }
        let stop: *const AtomicBool = cancel;
        // SAFETY: llama.cpp calls this only inside `load_from_file`, while `cancel` is borrowed.
        let params = params.with_progress_callback(move |_| go_on(unsafe { &*stop }).is_ok());

        logs::forget_error();
        let model = LlamaModel::load_from_file(&BACKEND, path, &params);
        go_on(cancel)?;
        let threads = options.threads.unwrap_or_else(cpu::threads).max(1);
        Ok(Engine {
            model: model.map_err(|error| LlmError::Load(reason(&error)))?,
            threads: i32::try_from(threads).unwrap_or(i32::MAX),
            context: NonZeroU32::new(options.context.max(STEP)).expect("STEP is not zero"),
        })
    }

    /// Lets the model answer `prompt`, which must be complete with all control
    /// tokens of the model's chat format. `on_text` gets the answer piece by piece.
    pub fn generate(
        &mut self,
        prompt: &str,
        sampling: &Sampling,
        cancel: &AtomicBool,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<Generated, LlmError> {
        let start = Instant::now();
        go_on(cancel)?;
        let vocabulary = self.model.vocab();
        let tokens = vocabulary.tokenize(prompt.replace('\0', "").as_bytes(), true, true);
        if tokens.is_empty() {
            return Err(LlmError::Generate("puste polecenie".to_owned()));
        }
        let size = self.context.get() as usize;
        if tokens.len() >= size {
            return Err(LlmError::PromptTooLong {
                tokens: tokens.len(),
                context: size,
            });
        }

        // These models cannot be rewound to an earlier token, so every answer
        // starts in a new context. That costs about 20 ms.
        let mut context = self.new_context()?;
        let mut batch = LlamaBatch::new(STEP as usize, 1);
        read_prompt(&mut context, &mut batch, &tokens, cancel)?;

        let mut sampler = sampler(sampling, self.model.n_vocab());
        let mut joiner = Utf8Joiner::new();
        let mut answer = Generated {
            text: String::new(),
            prompt_tokens: tokens.len(),
            generated_tokens: 0,
            first_text_ms: 0,
            total_ms: 0,
            finished: false,
        };
        for position in (tokens.len()..size).take(sampling.max_tokens as usize) {
            go_on(cancel)?;
            // `sample` also tells the penalties about the token. A call of
            // `accept`, as in the examples of the crate, would count it twice.
            let token = sampler.sample(&context, -1);
            if vocabulary.is_eog(token) {
                answer.finished = true;
                break;
            }
            answer.generated_tokens += 1;
            let text = joiner.push(&vocabulary.token_to_piece(token, false, None));
            if !text.is_empty() {
                if answer.text.is_empty() {
                    answer.first_text_ms = milliseconds(start);
                }
                answer.text.push_str(&text);
                on_text(&text);
            }
            decode(&mut context, &mut batch, &[token], position, true)?;
        }
        go_on(cancel)?;

        answer.total_ms = milliseconds(start);
        if answer.text.trim().is_empty() {
            return Err(LlmError::EmptyAnswer);
        }
        Ok(answer)
    }

    fn new_context(&self) -> Result<LlamaContext<'_>, LlmError> {
        let params = LlamaContextParams::default()
            .with_n_ctx(Some(self.context))
            .with_n_batch(STEP)
            .with_n_ubatch(STEP)
            .with_n_threads(self.threads)
            .with_n_threads_batch(self.threads);
        logs::forget_error();
        self.model
            .new_context(&BACKEND, params)
            .map_err(|error| LlmError::Generate(reason(&error)))
    }
}

fn read_prompt(
    context: &mut LlamaContext<'_>,
    batch: &mut LlamaBatch<'_>,
    tokens: &[LlamaToken],
    cancel: &AtomicBool,
) -> Result<(), LlmError> {
    let mut position = 0;
    for step in tokens.chunks(STEP as usize) {
        go_on(cancel)?;
        let last = position + step.len() == tokens.len();
        decode(context, batch, step, position, last)?;
        position += step.len();
    }
    Ok(())
}

/// Feeds at most `STEP` tokens to the model. `predict`: it is about to be asked
/// what follows the last one.
fn decode(
    context: &mut LlamaContext<'_>,
    batch: &mut LlamaBatch<'_>,
    tokens: &[LlamaToken],
    position: usize,
    predict: bool,
) -> Result<(), LlmError> {
    batch.clear();
    for (index, token) in tokens.iter().enumerate() {
        let predict = predict && index + 1 == tokens.len();
        batch
            .add(*token, (position + index) as i32, &[0], predict)
            .map_err(|error| LlmError::Generate(error.to_string()))?;
    }
    logs::forget_error();
    context
        .decode(batch)
        .map_err(|error| LlmError::Generate(reason(&error)))
}

fn sampler(sampling: &Sampling, vocabulary: i32) -> LlamaSampler {
    // The order of llama.cpp's own programs. Neutral values switch a step off.
    let mut steps = vec![
        LlamaSampler::penalties(
            vocabulary,
            PENALTY_WINDOW,
            sampling.repeat_penalty,
            0.0,
            0.0,
        ),
        LlamaSampler::top_k(sampling.top_k),
        LlamaSampler::top_p(sampling.top_p, 1),
    ];
    if sampling.temperature > 0.0 {
        steps.push(LlamaSampler::temp(sampling.temperature));
        steps.push(LlamaSampler::dist(sampling.seed));
    } else {
        steps.push(LlamaSampler::greedy());
    }
    LlamaSampler::chain_simple(steps)
}

fn go_on(cancel: &AtomicBool) -> Result<(), LlmError> {
    if cancel.load(Ordering::Relaxed) {
        Err(LlmError::Cancelled)
    } else {
        Ok(())
    }
}

/// What llama.cpp wrote to its log, or else what the wrapper knows, which is not much.
fn reason(error: &dyn std::error::Error) -> String {
    logs::first_error().unwrap_or_else(|| error.to_string())
}

fn milliseconds(since: Instant) -> u64 {
    since.elapsed().as_millis() as u64
}
