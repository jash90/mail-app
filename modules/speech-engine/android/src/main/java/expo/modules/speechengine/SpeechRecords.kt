package expo.modules.speechengine

import expo.modules.kotlin.exception.CodedException
import expo.modules.kotlin.records.Field
import expo.modules.kotlin.records.Record
import expo.modules.kotlin.types.Enumerable

enum class ModelKind(val value: String) : Enumerable {
  PIPER("piper"),
  SUPERTONIC("supertonic")
}

class ModelOptions : Record {
  @Field val kind: ModelKind = ModelKind.PIPER
  @Field val directory: String = ""

  /** The .onnx file of a Piper voice. */
  @Field val modelFile: String = ""
  @Field val threads: Int = 2
}

class SpeechOptions : Record {
  @Field val language: String = "en"
  @Field val speaker: Int = 0
  @Field val steps: Int = 5

  /** Seconds of silence at the end of the file. */
  @Field val silenceAfter: Double = 0.0
}

internal class ModelFileMissingException(name: String) :
  CodedException("ERR_SPEECH_MODEL_MISSING", "The voice file $name is missing", null)

internal class ModelNotLoadedException :
  CodedException("ERR_SPEECH_NOT_LOADED", "No voice is loaded", null)

internal class SynthesisFailedException(reason: String, cause: Throwable? = null) :
  CodedException("ERR_SPEECH_FAILED", "The voice could not read the text: $reason", cause)
