import { BottomSheet } from '@/src/shared/components/BottomSheet';
import Icon from '@expo/vector-icons/SimpleLineIcons';
import { useState } from 'react';
import { Alert, Pressable, Text, View } from 'react-native';
import { useVoiceSample } from '../hooks/useVoiceSample';
import { useVoices } from '../hooks/useVoices';
import type { Voice } from '../services/voices';
import { VoiceOption } from './VoiceOption';

/** The settings row that shows the voice in use and lets the user change it. */
export function VoicePicker() {
  const [isOpen, setIsOpen] = useState(false);
  const { voices, chooseVoice, download, cancelDownload, removeVoice } =
    useVoices();
  const sample = useVoiceSample();
  const chosenName = voices.find(({ isChosen }) => isChosen)?.voice.name;

  const close = () => {
    sample.stop();
    setIsOpen(false);
  };

  const confirmDelete = (voice: Voice) =>
    Alert.alert(
      `Delete ${voice.name}?`,
      'You can download the voice again at any time.',
      [
        { text: 'Cancel', style: 'cancel' },
        {
          text: 'Delete',
          style: 'destructive',
          onPress: () => removeVoice(voice),
        },
      ],
    );

  return (
    <>
      <Pressable
        className="flex-row items-center justify-between rounded-xl bg-zinc-900 px-4 py-3.5"
        onPress={() => setIsOpen(true)}
        accessibilityRole="button"
        accessibilityLabel={`Voice, now ${chosenName}`}
      >
        <View className="flex-row items-center gap-3">
          <Icon name="volume-2" size={18} color="#a1a1aa" />
          <Text className="text-base text-white">Voice</Text>
        </View>
        <View className="shrink flex-row items-center gap-3 pl-4">
          <Text className="shrink text-base text-zinc-400" numberOfLines={1}>
            {chosenName}
          </Text>
          <Icon name="arrow-right" size={14} color="#52525b" />
        </View>
      </Pressable>
      <BottomSheet
        isOpen={isOpen}
        title="Voice"
        hint="Reads the summaries of your mail aloud. Your mail stays on the phone, only the voice itself is downloaded."
        onClose={close}
      >
        <View className="gap-1">
          {voices.map(({ voice, isChosen, status }) => (
            <VoiceOption
              key={voice.id}
              voice={voice}
              status={status}
              isChosen={isChosen}
              isSampleOn={sample.voiceId === voice.id}
              isSampleWaiting={sample.voiceId === voice.id && sample.isWaiting}
              onChoose={() => chooseVoice(voice)}
              onDownload={() => download(voice)}
              onCancelDownload={() => cancelDownload(voice)}
              onToggleSample={() =>
                sample.voiceId === voice.id ? sample.stop() : sample.play(voice)
              }
              onDelete={() => confirmDelete(voice)}
            />
          ))}
          {sample.error && (
            <Text className="px-4 text-sm text-red-400">{sample.error}</Text>
          )}
        </View>
      </BottomSheet>
    </>
  );
}
