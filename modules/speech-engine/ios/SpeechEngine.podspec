Pod::Spec.new do |s|
  s.name           = 'SpeechEngine'
  s.version        = '1.0.0'
  s.summary        = 'Text to speech on the phone with sherpa-onnx'
  s.description    = 'Reads text aloud with a downloaded Piper or Supertonic voice'
  s.author         = ''
  s.homepage       = 'https://github.com/k2-fsa/sherpa-onnx'
  s.platforms      = { :ios => '16.4' }
  s.source         = { git: '' }
  s.static_framework = true

  s.dependency 'ExpoModulesCore'

  s.pod_target_xcconfig = {
    'DEFINES_MODULE' => 'YES',
  }

  s.source_files = '*.swift'
  # Put here by scripts/download-speech-engine.js
  s.vendored_frameworks = [
    'Frameworks/sherpa-onnx.xcframework',
    'Frameworks/onnxruntime.xcframework',
  ]
  s.frameworks = 'Foundation', 'Accelerate', 'CoreML'
  s.libraries = 'c++'
end
