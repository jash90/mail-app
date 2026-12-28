package expo.modules.speechengine

import expo.modules.kotlin.functions.Coroutine
import expo.modules.kotlin.modules.Module
import expo.modules.kotlin.modules.ModuleDefinition
import kotlinx.coroutines.asCoroutineDispatcher
import kotlinx.coroutines.withContext
import java.util.concurrent.Executors

class SpeechEngineModule : Module() {
  private val synthesizer = SpeechSynthesizer()

  // One thread for everything, so a model is never freed while it still speaks
  private val worker = Executors.newSingleThreadExecutor().asCoroutineDispatcher()

  override fun definition() = ModuleDefinition {
    Name("SpeechEngine")

    AsyncFunction("load") Coroutine { model: ModelOptions ->
      withContext(worker) { synthesizer.load(model) }
    }

    AsyncFunction("synthesize") Coroutine { text: String, outputPath: String, options: SpeechOptions ->
      withContext(worker) { synthesizer.synthesize(text, outputPath, options) }
    }

    AsyncFunction("unload") Coroutine { ->
      withContext(worker) { synthesizer.unload() }
    }

    OnDestroy {
      worker.executor.execute { synthesizer.unload() }
      worker.close()
    }
  }
}
