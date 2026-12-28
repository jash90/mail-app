import { useEffect, useRef, useState } from 'react';
import { getErrorMessage } from '@/src/shared/services/errors';
import { isAbortError } from '../services/abort';
import { endSpeech, speak } from '../services/speak';
import type { Voice } from '../services/voices';

/** Has what is hard to read: a name, a date, an amount and an English word. */
const SAMPLE_TEXT =
  'Cześć! Tak brzmią podsumowania Twojej poczty. Katarzyna Wójcik prosi o opłacenie faktury na 249,50 zł do 14 stycznia, a GitHub zgłasza nowy błąd w projekcie.';

interface SampleState {
  voiceId: string | null;
  isWaiting: boolean;
  error: string | null;
}

const SILENT: SampleState = { voiceId: null, isWaiting: false, error: null };

/** Reads a short Polish text in any downloaded voice, chosen or not. */
export function useVoiceSample() {
  const [state, setState] = useState(SILENT);
  const runRef = useRef<AbortController | null>(null);

  const stop = () => {
    if (!runRef.current) return;
    runRef.current = null;
    setState(SILENT);
    endSpeech();
  };

  const play = async (voice: Voice) => {
    const run = new AbortController();
    runRef.current = run;
    setState({ voiceId: voice.id, isWaiting: true, error: null });
    let error: string | null = null;
    try {
      await speak(
        { id: 'sample', text: SAMPLE_TEXT, language: 'pl' },
        {
          voice,
          signal: run.signal,
          onWaiting: (isWaiting) => {
            if (runRef.current === run) setState((s) => ({ ...s, isWaiting }));
          },
        },
      );
    } catch (reason) {
      if (isAbortError(reason)) {
        // Stopped, or the summaries are being read now and must go on
        if (runRef.current === run) setState(SILENT);
        return;
      }
      error = getErrorMessage(reason);
    }
    runRef.current = null;
    setState({ ...SILENT, error });
    endSpeech();
  };

  useEffect(
    () => () => {
      runRef.current?.abort();
    },
    [],
  );

  return { ...state, play, stop };
}
