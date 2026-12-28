import ExpoModulesCore

enum ModelKind: String, Enumerable {
  case piper
  case supertonic
}

struct ModelOptions: Record {
  @Field var kind: ModelKind = .piper
  @Field var directory: String = ""
  /// The .onnx file of a Piper voice.
  @Field var modelFile: String = ""
  @Field var threads: Int = 2
}

struct SpeechOptions: Record {
  @Field var language: String = "en"
  @Field var speaker: Int = 0
  @Field var steps: Int = 5
  /// Seconds of silence at the end of the file.
  @Field var silenceAfter: Double = 0
}
