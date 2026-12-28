private let loudnessOfSilence: Float = 0.01
private let keptSeconds = 0.05

/// Cuts the silence before and after the speech. Supertonic makes over a second
/// of it for each text, which would be heard between any two sentences.
func trimSilence(
  _ samples: UnsafeBufferPointer<Float>, sampleRate: Int
) -> Slice<UnsafeBufferPointer<Float>> {
  guard let first = samples.firstIndex(where: { abs($0) > loudnessOfSilence }),
    let last = samples.lastIndex(where: { abs($0) > loudnessOfSilence })
  else { return samples[...] }
  let kept = Int(keptSeconds * Double(sampleRate))
  return samples[max(0, first - kept)..<min(samples.count, last + 1 + kept)]
}
