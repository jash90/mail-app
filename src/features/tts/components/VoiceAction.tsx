import Icon from '@expo/vector-icons/SimpleLineIcons';
import type { ComponentProps } from 'react';
import { ActivityIndicator, Pressable, Text } from 'react-native';

interface VoiceActionProps {
  icon: ComponentProps<typeof Icon>['name'];
  label: string;
  /** Says for a screen reader which voice the button is for. */
  voiceName: string;
  isBusy?: boolean;
  onPress: () => void;
}

/** A small button under a voice, such as the one that plays a sample. */
export function VoiceAction({
  icon,
  label,
  voiceName,
  isBusy,
  onPress,
}: VoiceActionProps) {
  return (
    <Pressable
      className="min-h-[44px] flex-row items-center gap-2 rounded-full bg-zinc-800 px-4"
      onPress={onPress}
      accessibilityRole="button"
      accessibilityLabel={`${label}, ${voiceName}`}
    >
      {isBusy ? (
        <ActivityIndicator size="small" color="#818cf8" />
      ) : (
        <Icon name={icon} size={14} color="#a1a1aa" />
      )}
      <Text className="text-sm text-white">{label}</Text>
    </Pressable>
  );
}
