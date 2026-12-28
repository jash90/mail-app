import Foundation
import SherpaOnnxC

enum SpeechModelKind {
  case piper(modelFile: String)
  case supertonic
}

enum SpeechError: LocalizedError {
  case modelFileMissing(String)
  case modelNotLoaded
  case modelBroken
  case noSound

  var errorDescription: String? {
    switch self {
    case .modelFileMissing(let name): return "The voice file \(name) is missing"
    case .modelNotLoaded: return "No voice is loaded"
    case .modelBroken: return "The voice could not be opened"
    case .noSound: return "The voice could not read the text: no sound came out"
    }
  }
}

/// Turns text into a WAV file with the loaded voice. Use it from one queue.
final class SpeechSynthesizer {
  private var engine: OpaquePointer?
  private var needsDecomposedText = false

  deinit { unload() }

  func load(kind: SpeechModelKind, directory: String, threads: Int) throws {
    unload()
    // The library makes its own copy of the paths, so these live for this call
    let strings = CStrings()
    defer { withExtendedLifetime(strings) {} }
    // The library ends the whole app when a file is missing, so look first
    func file(_ name: String) throws -> UnsafePointer<CChar> {
      let path = "\(directory)/\(name)"
      let size = try? FileManager.default.attributesOfItem(atPath: path)[.size] as? Int
      guard let size, size > 0 else { throw SpeechError.modelFileMissing(name) }
      return strings.add(path)
    }

    var config = SherpaOnnxOfflineTtsConfig()
    config.max_num_sentences = 1
    config.silence_scale = 0.2
    config.model.num_threads = Int32(threads)
    // Debug output would print the text of private mail to the device log
    config.model.debug = 0
    config.model.provider = strings.add("cpu")

    switch kind {
    case .piper(let modelFile):
      config.model.vits.model = try file(modelFile)
      config.model.vits.tokens = try file("tokens.txt")
      _ = try file("espeak-ng-data/phontab")
      config.model.vits.data_dir = strings.add("\(directory)/espeak-ng-data")
      config.model.vits.noise_scale = 0.667
      config.model.vits.noise_scale_w = 0.8
      config.model.vits.length_scale = 1
      needsDecomposedText = false
    case .supertonic:
      config.model.supertonic.duration_predictor = try file("duration_predictor.int8.onnx")
      config.model.supertonic.text_encoder = try file("text_encoder.int8.onnx")
      config.model.supertonic.vector_estimator = try file("vector_estimator.int8.onnx")
      config.model.supertonic.vocoder = try file("vocoder.int8.onnx")
      config.model.supertonic.tts_json = try file("tts.json")
      config.model.supertonic.unicode_indexer = try file("unicode_indexer.bin")
      config.model.supertonic.voice_style = try file("voice.bin")
      needsDecomposedText = true
    }

    guard let created = SherpaOnnxCreateOfflineTts(&config) else { throw SpeechError.modelBroken }
    engine = created
  }

  /// Returns the length of the audio in seconds.
  func synthesize(
    _ text: String, outputPath: String, language: String, speaker: Int, steps: Int,
    silenceAfter: Double
  ) throws -> Double {
    guard let engine else { throw SpeechError.modelNotLoaded }
    let strings = CStrings()
    defer { withExtendedLifetime(strings) {} }
    var config = SherpaOnnxGenerationConfig()
    config.silence_scale = 0.2
    config.speed = 1
    config.sid = Int32(speaker)
    config.num_steps = Int32(steps)
    config.extra = strings.add("{\"lang\":\"\(language)\"}")

    // Supertonic knows only base letters and combining marks, and this version of
    // the library leaves out a letter such as "ą" that is not split into them
    let input = needsDecomposedText ? text.decomposedStringWithCompatibilityMapping : text
    guard let audio = SherpaOnnxOfflineTtsGenerateWithConfig(engine, strings.add(input), &config, nil, nil)
    else { throw SpeechError.noSound }
    defer { SherpaOnnxDestroyOfflineTtsGeneratedAudio(audio) }

    let count = Int(audio.pointee.n)
    guard count > 0, let samples = audio.pointee.samples else { throw SpeechError.noSound }
    let sampleRate = Int(audio.pointee.sample_rate)
    let sound = trimSilence(UnsafeBufferPointer(start: samples, count: count), sampleRate: sampleRate)
    let silence = Int(silenceAfter * Double(sampleRate))
    try writeWav(
      to: URL(fileURLWithPath: outputPath),
      samples: sound,
      silence: silence,
      sampleRate: sampleRate
    )
    return Double(sound.count + silence) / Double(sampleRate)
  }

  func unload() {
    if let engine { SherpaOnnxDestroyOfflineTts(engine) }
    engine = nil
  }
}

/// C copies of strings, freed together.
private final class CStrings {
  private var copies: [UnsafeMutablePointer<CChar>] = []

  func add(_ string: String) -> UnsafePointer<CChar> {
    let copy = strdup(string)!
    copies.append(copy)
    return UnsafePointer(copy)
  }

  deinit { copies.forEach { free($0) } }
}
