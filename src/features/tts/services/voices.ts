export type SpeechLanguage = 'pl' | 'en';

/** Files of a voice as published by sherpa-onnx, one archive for each model. */
export interface VoiceModel {
  /** Name of the archive and of the folder inside it. */
  name: string;
  kind: 'piper' | 'supertonic';
  /** The .onnx file of a Piper voice. */
  modelFile?: string;
  sha256: string;
  downloadSize: number;
  unpackedSize: number;
  /** Exact sizes of files that must be there, to notice an unfinished unpack. */
  files: Record<string, number>;
}

export interface Voice {
  id: string;
  name: string;
  description: string;
  models: Record<SpeechLanguage, VoiceModel>;
  /** Which of the speakers inside the model reads. */
  speaker: number;
  /** Supertonic only: more steps sound cleaner and take longer. */
  steps: number;
}

const ESPEAK_FILES = {
  'espeak-ng-data/phontab': 55_796,
  'espeak-ng-data/phondata': 550_424,
  'espeak-ng-data/phonindex': 39_074,
  'espeak-ng-data/intonations': 2_040,
  'espeak-ng-data/pl_dict': 76_730,
  'espeak-ng-data/en_dict': 166_944,
};

const SUPERTONIC_3: VoiceModel = {
  name: 'sherpa-onnx-supertonic-3-tts-int8-2026-05-11',
  kind: 'supertonic',
  sha256: '82fa96f91c4ef8abaae3a14a3f4153facf88bed821d1f7331cec2700f432c427',
  downloadSize: 128_774_318,
  unpackedSize: 145_400_000,
  files: {
    'duration_predictor.int8.onnx': 3_700_147,
    'text_encoder.int8.onnx': 36_416_150,
    'vector_estimator.int8.onnx': 78_400_833,
    'vocoder.int8.onnx': 25_991_073,
    'tts.json': 8_253,
    'unicode_indexer.bin': 262_144,
    'voice.bin': 517_168,
  },
};

const PIPER_POLISH: VoiceModel = {
  name: 'vits-piper-pl_PL-meski_wg_glos-medium',
  kind: 'piper',
  modelFile: 'pl_PL-meski_wg_glos-medium.onnx',
  sha256: '52e092f458470d109ccc1420fb615ed8354a67c0a4b38c9d800a4b97296673d7',
  downloadSize: 67_246_175,
  unpackedSize: 82_700_000,
  files: {
    'pl_PL-meski_wg_glos-medium.onnx': 63_516_206,
    'tokens.txt': 940,
    ...ESPEAK_FILES,
  },
};

const PIPER_ENGLISH: VoiceModel = {
  name: 'vits-piper-en_US-ryan-medium',
  kind: 'piper',
  modelFile: 'en_US-ryan-medium.onnx',
  sha256: 'c546af78b6395b4e7c4ce1ed899438b64426a362f5d4ec5fecd090ded9ad7505',
  downloadSize: 67_213_100,
  unpackedSize: 82_300_000,
  files: {
    'en_US-ryan-medium.onnx': 63_149_198,
    'tokens.txt': 921,
    ...ESPEAK_FILES,
  },
};

/** The first one is the default. */
export const VOICES: Voice[] = [
  {
    id: 'piper-medium',
    name: 'Piper',
    description: 'A man. Starts sooner, one part for each language.',
    models: { pl: PIPER_POLISH, en: PIPER_ENGLISH },
    speaker: 0,
    steps: 0,
  },
  {
    id: 'supertonic-3-f1',
    name: 'Supertonic',
    description: 'A woman. Starts later, one part for both languages.',
    models: { pl: SUPERTONIC_3, en: SUPERTONIC_3 },
    speaker: 0,
    steps: 8,
  },
];

export const DEFAULT_VOICE = VOICES[0]!;

/** No choice yet, or a voice no longer offered, means the default. */
export const resolveVoice = (id: string | null): Voice =>
  VOICES.find((voice) => voice.id === id) ?? DEFAULT_VOICE;

export function getVoiceModels({ models }: Voice): VoiceModel[] {
  return [...new Set(Object.values(models))];
}

export const toMegabytes = (bytes: number): number =>
  Math.round(bytes / 1_000_000);

export const getModelUrl = ({ name }: VoiceModel): string =>
  `https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/${name}.tar.bz2`;
