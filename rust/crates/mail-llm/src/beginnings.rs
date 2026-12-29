//! What the model knows from earlier prompts. Those of the app begin with the
//! same instruction, and a processor needs longer to read that than to write the
//! answer.

use llama_cpp_2::context::LlamaContext;
use llama_cpp_2::context::session::{LlamaStateSeqFlags, SeqState};
use llama_cpp_2::token::LlamaToken;

use crate::LlmError;

/// The app has one instruction for Polish mail and one for any other. With
/// Qwen 3.5 2B each takes 22 MB.
const LIMIT: usize = 2;

/// The first steps of the latest prompts, the last one in front.
#[derive(Default)]
pub struct Beginnings(Vec<Beginning>);

struct Beginning {
    tokens: Vec<LlamaToken>,
    /// Of the model after it has read them.
    state: SeqState,
}

impl Beginnings {
    /// Brings a new context into the state that it would have after the beginning
    /// of this prompt. Returns the number of tokens that need not be read.
    pub fn recall(
        &mut self,
        context: &mut LlamaContext<'_>,
        prompt: &[LlamaToken],
    ) -> Result<usize, LlmError> {
        // The last token has to be read in any case: the question is what follows it.
        let is_part =
            |it: &Beginning| it.tokens.len() < prompt.len() && prompt.starts_with(&it.tokens);
        let Some(place) = self.0.iter().position(is_part) else {
            return Ok(0);
        };
        // If it does not fit, it is gone, and the next prompt is read from the start.
        let beginning = self.0.remove(place);
        context
            .state_seq_set(&beginning.state, 0)
            .map_err(|error| LlmError::Generate(error.to_string()))?;
        let known = beginning.tokens.len();
        self.0.insert(0, beginning);
        Ok(known)
    }

    /// `tokens` is all that this context has read so far. It has to be a whole
    /// step, so that the rest of a prompt is computed in the same portions with
    /// and without it. In other portions a processor gets other last digits, and
    /// the model often writes another text.
    pub fn keep(&mut self, context: &LlamaContext<'_>, tokens: &[LlamaToken]) {
        // Without it the next prompt only takes longer.
        if let Ok(state) = context.state_seq_get(0, LlamaStateSeqFlags::empty()) {
            let tokens = tokens.to_vec();
            self.0.truncate(LIMIT - 1);
            self.0.insert(0, Beginning { tokens, state });
        }
    }
}
