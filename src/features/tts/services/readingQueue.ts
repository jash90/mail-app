import { getErrorMessage } from '@/src/shared/services/errors';
import type { TTSTrack } from '../types';
import { abortable, isAbortError } from './abort';
import type { Speech } from './speak';

export interface ReadingState {
  /** The summary being read. Its mail may have left the list meanwhile. */
  track: TTSTrack | null;
  /** The reading was started and nothing can be heard yet. */
  isWaiting: boolean;
  isPaused: boolean;
  error: string | null;
}

export interface ReadingQueueDeps {
  speak: (
    speech: Speech,
    options: { signal: AbortSignal; onWaiting: (isWaiting: boolean) => void },
  ) => Promise<void>;
  prepare: (speech: Speech, signal: AbortSignal) => Promise<void>;
  pause: () => void;
  resume: () => void;
  /** Called when nothing more will be read. */
  end: () => void;
}

const IDLE: ReadingState = {
  track: null,
  isWaiting: false,
  isPaused: false,
  error: null,
};

const toSpeech = ({ threadId, fullSummary, lang }: TTSTrack): Speech => ({
  id: threadId,
  text: fullSummary,
  language: lang,
});

/** Reads the summaries one after another and follows changes of the list. */
export class ReadingQueue {
  private state = IDLE;
  private tracks: TTSTrack[] = [];
  private isMoreComing = false;
  /** Where the current track is, or was before its mail left the list. */
  private position = 0;
  private run: AbortController | null = null;
  private readonly listeners = new Set<() => void>();

  constructor(private readonly deps: ReadingQueueDeps) {}

  getState = (): ReadingState => this.state;

  subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => {
      this.listeners.delete(listener);
    };
  };

  /** The list changes when mail comes, is read, or gets its summary. */
  setTracks(tracks: TTSTrack[], isMoreComing: boolean): void {
    this.tracks = tracks;
    this.isMoreComing = isMoreComing;
    this.followCurrent();
    this.notify();
  }

  setPaused(isPaused: boolean): void {
    if (this.state.track && !this.state.error) this.update({ isPaused });
  }

  play = (): void => this.readFrom(this.tracks[0]);

  pause = (): void => this.deps.pause();

  /** Goes on, or tries again after an error. */
  resume = (): void => {
    if (this.state.error) this.readFrom(this.state.track);
    else this.deps.resume();
  };

  next = (): void => this.readFrom(this.getNext());

  prev = (): void => this.readFrom(this.tracks[Math.max(0, this.position - 1)]);

  stop = (): void => {
    this.reset();
    this.deps.end();
  };

  private reset(): void {
    this.run?.abort();
    this.run = null;
    this.position = 0;
    this.state = IDLE;
    this.notify();
  }

  private update(change: Partial<ReadingState>): void {
    this.state = { ...this.state, ...change };
    this.notify();
  }

  private notify(): void {
    [...this.listeners].forEach((listener) => listener());
  }

  private findCurrent(): number {
    const id = this.state.track?.threadId;
    return this.tracks.findIndex(({ threadId }) => threadId === id);
  }

  private followCurrent(): void {
    const index = this.findCurrent();
    if (index >= 0) this.position = index;
  }

  /** When the current mail left the list, the next one took its place. */
  private getNext(): TTSTrack | undefined {
    const isCurrentInList = this.findCurrent() >= 0;
    return this.tracks[isCurrentInList ? this.position + 1 : this.position];
  }

  /** Without a track it waits for one that is still being summarized. */
  private readFrom(track?: TTSTrack | null): void {
    this.run?.abort();
    const run = new AbortController();
    this.run = run;
    this.read(run.signal, track).catch((error) => {
      if (run.signal.aborted) return;
      // Something else, such as a voice sample, is being read now
      if (isAbortError(error)) this.reset();
      else this.fail(error);
    });
  }

  private fail(error: unknown): void {
    console.warn('[TTS] Reading failed:', error);
    this.run?.abort();
    this.run = null;
    this.update({
      isWaiting: false,
      isPaused: true,
      error: getErrorMessage(error),
    });
  }

  private async read(
    signal: AbortSignal,
    first?: TTSTrack | null,
  ): Promise<void> {
    let track = first ?? (await this.waitForNext(signal));
    while (track) {
      this.update({ track, isWaiting: true, isPaused: false, error: null });
      this.followCurrent();
      await this.readTrack(track, signal);
      while (this.state.isPaused) await this.waitForChange(signal);
      track = await this.waitForNext(signal);
    }
    this.stop();
  }

  private readTrack(track: TTSTrack, signal: AbortSignal): Promise<void> {
    let isNextPrepared = false;
    return this.deps.speak(toSpeech(track), {
      signal,
      onWaiting: (isWaiting) => {
        if (signal.aborted) return;
        this.update({ isWaiting });
        if (isWaiting || isNextPrepared) return;
        isNextPrepared = true;
        this.prepareNext(signal);
      },
    });
  }

  /** Its errors are told when its turn comes. */
  private prepareNext(signal: AbortSignal): void {
    const next = this.getNext();
    if (next) this.deps.prepare(toSpeech(next), signal).catch(() => {});
  }

  private async waitForNext(
    signal: AbortSignal,
  ): Promise<TTSTrack | undefined> {
    while (!this.getNext() && this.isMoreComing) {
      this.update({ isWaiting: true });
      await this.waitForChange(signal);
    }
    return this.getNext();
  }

  private waitForChange(signal: AbortSignal): Promise<void> {
    let unsubscribe = () => {};
    const change = new Promise<void>((resolve) => {
      unsubscribe = this.subscribe(resolve);
    });
    return abortable(change, signal).finally(() => unsubscribe());
  }
}
