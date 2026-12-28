package expo.modules.speechengine

private const val LOUDNESS_OF_SILENCE = 0.01f
private const val KEPT_SECONDS = 0.05

/**
 * Cuts the silence before and after the speech. Supertonic makes over a second
 * of it for each text, which would be heard between any two sentences.
 */
internal fun trimSilence(samples: FloatArray, sampleRate: Int): FloatArray {
  val isSound = { sample: Float -> sample > LOUDNESS_OF_SILENCE || sample < -LOUDNESS_OF_SILENCE }
  val first = samples.indexOfFirst(isSound)
  if (first < 0) return samples
  val kept = (KEPT_SECONDS * sampleRate).toInt()
  return samples.copyOfRange(
    (first - kept).coerceAtLeast(0),
    (samples.indexOfLast(isSound) + 1 + kept).coerceAtMost(samples.size)
  )
}
