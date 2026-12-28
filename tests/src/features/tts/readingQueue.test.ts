import { createAbortError } from '@/src/features/tts/services/abort';
import { ReadingQueue } from '@/src/features/tts/services/readingQueue';
import type { TTSTrack } from '@/src/features/tts/types';

const track = (threadId: string): TTSTrack => ({
  threadId,
  senderName: threadId,
  summarySnippet: '',
  fullSummary: `Summary of ${threadId}`,
  lang: 'pl',
});
const [a, b, c] = ['a', 'b', 'c'].map(track) as [TTSTrack, TTSTrack, TTSTrack];

const settle = () => new Promise((resolve) => setTimeout(resolve, 0));

function setUp(tracks: TTSTrack[], isMoreComing = false) {
  const spoken: {
    id: string;
    signal: AbortSignal;
    sound: () => void;
    finish: () => void;
    fail: (error: Error) => void;
  }[] = [];
  const deps = {
    speak: jest.fn(
      (
        { id }: { id: string },
        options: {
          signal: AbortSignal;
          onWaiting: (isWaiting: boolean) => void;
        },
      ) =>
        new Promise<void>((finish, fail) => {
          options.signal.addEventListener('abort', () =>
            fail(createAbortError()),
          );
          spoken.push({
            id,
            signal: options.signal,
            sound: () => options.onWaiting(false),
            finish,
            fail,
          });
        }),
    ),
    prepare: jest.fn(() => Promise.resolve()),
    pause: jest.fn(() => queue.setPaused(true)),
    resume: jest.fn(() => queue.setPaused(false)),
    end: jest.fn(),
  };
  const queue: ReadingQueue = new ReadingQueue(deps);
  queue.setTracks(tracks, isMoreComing);
  const ids = () => spoken.map(({ id }) => id);
  const last = () => spoken[spoken.length - 1]!;
  return { queue, deps, ids, last };
}

beforeEach(() => {
  jest.spyOn(console, 'warn').mockImplementation(() => {});
});

describe('ReadingQueue', () => {
  it('reads all tracks in order and then lets other apps play', async () => {
    const { queue, deps, ids, last } = setUp([a, b]);
    queue.play();
    expect(queue.getState()).toMatchObject({ track: a, isWaiting: true });
    last().sound();
    expect(queue.getState().isWaiting).toBe(false);
    last().finish();
    await settle();
    expect(ids()).toEqual(['a', 'b']);
    expect(deps.end).not.toHaveBeenCalled();
    last().finish();
    await settle();
    expect(queue.getState().track).toBeNull();
    expect(deps.end).toHaveBeenCalledTimes(1);
  });

  it('prepares the next track once the current one is heard', () => {
    const { queue, deps, last } = setUp([a, b]);
    queue.play();
    expect(deps.prepare).not.toHaveBeenCalled();
    last().sound();
    last().sound();
    expect(deps.prepare).toHaveBeenCalledTimes(1);
    expect(deps.prepare).toHaveBeenCalledWith(
      expect.objectContaining({ id: 'b' }),
      last().signal,
    );
  });

  it('keeps its place when mail comes or leaves while it reads', async () => {
    const { queue, ids, last } = setUp([a, b]);
    queue.play();
    queue.setTracks([c, a, b], false);
    expect(queue.getState().track).toBe(a);
    last().finish();
    await settle();
    expect(ids()).toEqual(['a', 'b']);
  });

  it('goes on with the next track when the current mail was opened', async () => {
    const { queue, ids, last } = setUp([a, b, c]);
    queue.play();
    queue.next();
    queue.setTracks([a, c], false);
    expect(queue.getState().track).toBe(b);
    last().finish();
    await settle();
    expect(ids()).toEqual(['a', 'b', 'c']);
  });

  it('does not read a track twice when the list changes at its end', async () => {
    const { queue, ids, last } = setUp([a, b]);
    queue.play();
    last().finish();
    queue.setTracks([a, b, c], false);
    await settle();
    expect(ids()).toEqual(['a', 'b']);
  });

  it('waits for a summary that is still being written', async () => {
    const { queue, deps, ids, last } = setUp([a], true);
    queue.play();
    last().finish();
    await settle();
    expect(queue.getState()).toMatchObject({ track: a, isWaiting: true });
    expect(deps.end).not.toHaveBeenCalled();
    queue.setTracks([a, b], false);
    await settle();
    expect(ids()).toEqual(['a', 'b']);
  });

  it('ends when no more summaries come', async () => {
    const { queue, deps, last } = setUp([a], true);
    queue.play();
    last().finish();
    await settle();
    queue.setTracks([a], false);
    await settle();
    expect(queue.getState().track).toBeNull();
    expect(deps.end).toHaveBeenCalledTimes(1);
  });

  it('moves to the next and the previous track and silences the last one', async () => {
    const { queue, ids, last } = setUp([a, b]);
    queue.play();
    const first = last();
    queue.next();
    expect(first.signal.aborted).toBe(true);
    queue.prev();
    queue.prev();
    expect(ids()).toEqual(['a', 'b', 'a', 'a']);
    queue.next();
    queue.next();
    await settle();
    expect(queue.getState().track).toBeNull();
  });

  it('stays silent after a stop', async () => {
    const { queue, deps, ids, last } = setUp([a, b]);
    queue.play();
    queue.stop();
    expect(last().signal.aborted).toBe(true);
    await settle();
    expect(ids()).toEqual(['a']);
    expect(queue.getState()).toMatchObject({ track: null, error: null });
    expect(deps.end).toHaveBeenCalledTimes(1);
  });

  it('does not start the next track while it is paused', async () => {
    const { queue, ids, last } = setUp([a, b]);
    queue.play();
    queue.pause();
    last().finish();
    await settle();
    expect(ids()).toEqual(['a']);
    queue.resume();
    await settle();
    expect(ids()).toEqual(['a', 'b']);
  });

  it('shows an error and tries the same track again', async () => {
    const { queue, deps, ids, last } = setUp([a, b]);
    queue.play();
    last().fail(new Error('No voice'));
    await settle();
    expect(queue.getState()).toEqual({
      track: a,
      isWaiting: false,
      isPaused: true,
      error: 'No voice',
    });
    queue.resume();
    expect(deps.resume).not.toHaveBeenCalled();
    expect(ids()).toEqual(['a', 'a']);
    expect(queue.getState().error).toBeNull();
  });

  it('gives way when something else is read, and does not silence it', async () => {
    const { queue, deps, last } = setUp([a, b]);
    queue.play();
    last().fail(createAbortError());
    await settle();
    expect(queue.getState().track).toBeNull();
    expect(deps.end).not.toHaveBeenCalled();
  });
});
