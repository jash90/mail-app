import { NativeModule, requireNativeModule } from 'expo';

export interface ModelOptions {
  kind: 'piper' | 'supertonic';
  directory: string;
  /** The .onnx file of a Piper voice. */
  modelFile?: string;
  threads: number;
}

export interface SpeechOptions {
  language: string;
  speaker: number;
  /** Supertonic only: more steps sound cleaner and take longer. */
  steps: number;
  /** Seconds of silence at the end of the file. */
  silenceAfter: number;
}

declare class SpeechEngineModule extends NativeModule<{}> {
  load(model: ModelOptions): Promise<void>;
  /** Writes a WAV file and returns its length in seconds. */
  synthesize(
    text: string,
    outputPath: string,
    options: SpeechOptions,
  ): Promise<number>;
  unload(): Promise<void>;
}

export default requireNativeModule<SpeechEngineModule>('SpeechEngine');
