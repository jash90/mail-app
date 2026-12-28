# AGENTS.md — TTS Feature

<!-- Scope: Rules for features/tts/ — offline TTS, choice of the voice, queue playback.
     Convention: Dev.to Feature-Based → features/tts/ with components/ + hooks/ + services/. -->

## Domain

`features/tts/` owns text-to-speech on the phone, the voices with their downloads, language detection, and queue-based email reading. It does not handle Gmail data, AI inference, or statistics.

## Structure

```
features/tts/
├── components/
│   ├── TTSPlayerBar.tsx      # Player above the inbox
│   ├── VoicePicker.tsx       # Settings row and sheet to choose, hear, download and delete a voice
│   ├── VoiceOption.tsx
│   └── VoiceAction.tsx
├── hooks/
│   ├── useEmailTTSQueue.ts   # Composes the two below for the inbox
│   ├── useTTSTracks.ts       # Summaries of unread mail as tracks
│   ├── useTTSPlayer.ts       # React side of ReadingQueue
│   ├── useVoices.ts          # Voices, their status, choice and deletion
│   ├── useVoiceSample.ts
│   └── useInstallLabel.ts
├── services/
│   ├── voices.ts             # Data: voices, their files, sizes and checksums
│   ├── modelFiles.ts         # Download, check, unpack and delete a model
│   ├── downloadConsent.ts    # Asks before a download without Wi-Fi
│   ├── voiceLibrary.ts       # What is installed or being downloaded (store)
│   ├── voiceStatus.ts        # The same in words for the user
│   ├── speechText.ts         # Numbers, dates, links, markdown → words (verbalis)
│   ├── speechParts.ts        # Text → parts that are made one after another
│   ├── speechEngine.ts       # One queue for the native engine, frees its memory
│   ├── speechAudio.ts        # Audio files, named by everything that changes the sound
│   ├── audioOutput.ts        # expo-audio wrapper
│   ├── speak.ts              # Reads one text aloud
│   ├── readingQueue.ts       # Reads tracks one after another
│   ├── deleteSpeechData.ts
│   ├── detectLang.ts         # franc-min
│   ├── sharedTask.ts
│   └── abort.ts
├── types.ts
└── index.ts                  # Public barrel
```

The native engine is the local Expo module `modules/speech-engine` (sherpa-onnx). `scripts/download-speech-engine.js` puts its binaries there after an install.

## Rules

- Never import `modules/speech-engine`, `expo-audio` or `verbalis` outside this feature
- **sherpa-onnx stays on 1.13.4.** Version 2 has no espeak-ng, without which Piper is silent, and later 1.13 releases have no iOS framework. 1.13.4 also drops letters such as "ą" for Supertonic, so the module splits them into base letter and mark (NFKD) first
- A new voice is an entry in `services/voices.ts`, where the first one is the default. The chosen one is kept in `shared/store/voiceStore.ts`
- The engine works on one job at a time. Everything goes through `speechEngine.ts`
- Do not use a timer for anything that must happen while reading: Android stops timers when the app is not in front. Pauses are in the audio
- Never log the text and keep `debug` of the engine off, because it prints the text
- Language detection uses `franc-min` — don't add alternative detection libraries
- TTS audio synthesis is CPU-intensive — respect `lib/resourceLock.ts` (`acquireSpeech`) when running alongside other operations
