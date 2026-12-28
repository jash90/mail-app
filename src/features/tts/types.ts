import type { ReadingState } from './services/readingQueue';
import type { SpeechLanguage } from './services/voices';

export interface TTSTrack {
  threadId: string;
  senderName: string;
  summarySnippet: string;
  fullSummary: string;
  lang: SpeechLanguage;
}

export interface TTSQueueState extends ReadingState {
  tracks: TTSTrack[];
  summarizing: boolean;
}
