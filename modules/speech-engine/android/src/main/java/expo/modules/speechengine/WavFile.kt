package expo.modules.speechengine

import java.io.File
import java.io.IOException
import java.nio.ByteBuffer
import java.nio.ByteOrder

private const val HEADER_SIZE = 44
private const val BYTES_PER_SAMPLE = 2

/** Writes mono 16-bit sound. The file appears under its name only when it is whole. */
internal fun writeWav(file: File, samples: FloatArray, sampleRate: Int) {
  val dataSize = samples.size * BYTES_PER_SAMPLE
  val bytes = ByteBuffer.allocate(HEADER_SIZE + dataSize).order(ByteOrder.LITTLE_ENDIAN).apply {
    put("RIFF".toByteArray())
    putInt(HEADER_SIZE - 8 + dataSize)
    put("WAVEfmt ".toByteArray())
    putInt(16)
    putShort(1)
    putShort(1)
    putInt(sampleRate)
    putInt(sampleRate * BYTES_PER_SAMPLE)
    putShort(BYTES_PER_SAMPLE.toShort())
    putShort(16)
    put("data".toByteArray())
    putInt(dataSize)
    for (sample in samples) {
      putShort((sample.coerceIn(-1f, 1f) * Short.MAX_VALUE).toInt().toShort())
    }
  }

  file.parentFile?.mkdirs()
  val partial = File("${file.path}.part")
  partial.writeBytes(bytes.array())
  if (!partial.renameTo(file)) {
    partial.delete()
    throw IOException("Could not name the sound file")
  }
}
