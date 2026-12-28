package expo.modules.speechengine

import com.k2fsa.sherpa.onnx.GenerationConfig
import com.k2fsa.sherpa.onnx.OfflineTts
import com.k2fsa.sherpa.onnx.OfflineTtsConfig
import com.k2fsa.sherpa.onnx.OfflineTtsModelConfig
import com.k2fsa.sherpa.onnx.OfflineTtsSupertonicModelConfig
import com.k2fsa.sherpa.onnx.OfflineTtsVitsModelConfig
import java.io.File
import java.text.Normalizer

/** Turns text into a WAV file with the loaded voice. Use it from one thread. */
internal class SpeechSynthesizer {
  private var engine: OfflineTts? = null
  private var kind = ModelKind.PIPER

  fun load(options: ModelOptions) {
    unload()
    val config = when (options.kind) {
      ModelKind.PIPER -> piperConfig(options)
      ModelKind.SUPERTONIC -> supertonicConfig(options)
    }
    engine = OfflineTts(config = OfflineTtsConfig(model = config))
    kind = options.kind
  }

  /** @return the length of the audio in seconds */
  fun synthesize(text: String, outputPath: String, options: SpeechOptions): Double {
    val tts = engine ?: throw ModelNotLoadedException()
    val audio = tts.generateWithConfig(
      if (kind == ModelKind.SUPERTONIC) decompose(text) else text,
      GenerationConfig(
        sid = options.speaker,
        numSteps = options.steps,
        extra = mapOf("lang" to options.language)
      )
    )
    if (audio.samples.isEmpty()) throw SynthesisFailedException("no sound came out")
    val sound = trimSilence(audio.samples, audio.sampleRate)
    val samples = sound.copyOf(sound.size + (options.silenceAfter * audio.sampleRate).toInt())

    try {
      writeWav(File(outputPath), samples, audio.sampleRate)
    } catch (error: java.io.IOException) {
      throw SynthesisFailedException("the sound could not be saved", error)
    }
    return samples.size.toDouble() / audio.sampleRate
  }

  fun unload() {
    engine?.release()
    engine = null
  }

  private fun piperConfig(options: ModelOptions) = OfflineTtsModelConfig(
    vits = OfflineTtsVitsModelConfig(
      model = requireFile(options, options.modelFile),
      tokens = requireFile(options, "tokens.txt"),
      dataDir = requireFile(options, "espeak-ng-data/phontab").removeSuffix("/phontab")
    ),
    numThreads = options.threads,
    // Debug output would print the text of private mail to the device log
    debug = false
  )

  private fun supertonicConfig(options: ModelOptions) = OfflineTtsModelConfig(
    supertonic = OfflineTtsSupertonicModelConfig(
      durationPredictor = requireFile(options, "duration_predictor.int8.onnx"),
      textEncoder = requireFile(options, "text_encoder.int8.onnx"),
      vectorEstimator = requireFile(options, "vector_estimator.int8.onnx"),
      vocoder = requireFile(options, "vocoder.int8.onnx"),
      ttsJson = requireFile(options, "tts.json"),
      unicodeIndexer = requireFile(options, "unicode_indexer.bin"),
      voiceStyle = requireFile(options, "voice.bin")
    ),
    numThreads = options.threads,
    debug = false
  )

  // The library ends the whole app when a file is missing, so look first
  private fun requireFile(options: ModelOptions, name: String): String {
    val file = File(options.directory, name)
    if (!file.isFile || file.length() == 0L) throw ModelFileMissingException(name)
    return file.absolutePath
  }

  // Supertonic knows only base letters and combining marks, and this version of
  // the library leaves out a letter such as "ą" that is not split into them
  private fun decompose(text: String) = Normalizer.normalize(text, Normalizer.Form.NFKD)
}
