import Foundation

/// Writes mono 16-bit sound with that many silent samples after it. The file
/// appears under its name only when it is whole.
func writeWav(
  to url: URL, samples: Slice<UnsafeBufferPointer<Float>>, silence: Int, sampleRate: Int
) throws {
  let bytesPerSample = 2
  let dataSize = (samples.count + silence) * bytesPerSample
  var bytes = Data(capacity: 44 + dataSize)

  func append<T: FixedWidthInteger>(_ value: T) {
    withUnsafeBytes(of: value.littleEndian) { bytes.append(contentsOf: $0) }
  }

  bytes.append(contentsOf: "RIFF".utf8)
  append(UInt32(36 + dataSize))
  bytes.append(contentsOf: "WAVEfmt ".utf8)
  append(UInt32(16))
  append(UInt16(1))
  append(UInt16(1))
  append(UInt32(sampleRate))
  append(UInt32(sampleRate * bytesPerSample))
  append(UInt16(bytesPerSample))
  append(UInt16(16))
  bytes.append(contentsOf: "data".utf8)
  append(UInt32(dataSize))
  for sample in samples {
    append(Int16(max(-1, min(1, sample)) * Float(Int16.max)))
  }
  bytes.append(Data(count: silence * bytesPerSample))

  try FileManager.default.createDirectory(
    at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
  try bytes.write(to: url, options: .atomic)
}
