import ExpoModulesCore

public class SpeechEngineModule: Module {
  private let synthesizer = SpeechSynthesizer()

  // One queue for everything, so a model is never freed while it still speaks
  private let worker = DispatchQueue(label: "expo.modules.speechengine", qos: .userInitiated)

  public func definition() -> ModuleDefinition {
    Name("SpeechEngine")

    AsyncFunction("load") { (model: ModelOptions) in
      try self.synthesizer.load(
        kind: model.kind == .piper ? .piper(modelFile: model.modelFile) : .supertonic,
        directory: model.directory,
        threads: model.threads
      )
    }.runOnQueue(worker)

    AsyncFunction("synthesize") { (text: String, outputPath: String, options: SpeechOptions) -> Double in
      try self.synthesizer.synthesize(
        text,
        outputPath: outputPath,
        language: options.language,
        speaker: options.speaker,
        steps: options.steps,
        silenceAfter: options.silenceAfter
      )
    }.runOnQueue(worker)

    AsyncFunction("unload") {
      self.synthesizer.unload()
    }.runOnQueue(worker)

    OnDestroy {
      let synthesizer = self.synthesizer
      worker.async { synthesizer.unload() }
    }
  }
}
