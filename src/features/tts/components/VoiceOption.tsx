import Icon from '@expo/vector-icons/SimpleLineIcons';
import { Pressable, Text, View } from 'react-native';
import type { VoiceStatus } from '../services/voiceStatus';
import type { Voice } from '../services/voices';
import { VoiceAction } from './VoiceAction';

interface VoiceOptionProps {
  voice: Voice;
  status: VoiceStatus;
  isChosen: boolean;
  isSampleOn: boolean;
  isSampleWaiting: boolean;
  onChoose: () => void;
  onDownload: () => void;
  onCancelDownload: () => void;
  onToggleSample: () => void;
  onDelete: () => void;
}

/** One voice in the list, with what can be done with it. */
export function VoiceOption({
  voice: { name, description },
  status,
  isChosen,
  isSampleOn,
  isSampleWaiting,
  onChoose,
  onDownload,
  onCancelDownload,
  onToggleSample,
  onDelete,
}: VoiceOptionProps) {
  const { isUsable, isComplete, isInstalling, hasFailed, label } = status;

  return (
    <View
      className={`rounded-xl px-4 py-3 ${isChosen ? 'bg-indigo-500/20' : ''}`}
    >
      <Pressable
        className="flex-row items-center gap-4"
        onPress={onChoose}
        disabled={isInstalling}
        accessibilityRole="radio"
        accessibilityLabel={`${name}. ${description} ${label}`}
        accessibilityState={{ checked: isChosen }}
      >
        <View className="flex-1">
          <Text
            className={`text-base font-semibold ${isChosen ? 'text-indigo-400' : 'text-white'}`}
          >
            {name}
          </Text>
          <Text className="text-sm text-zinc-400">{description}</Text>
          <Text
            className={`mt-1 text-sm ${hasFailed ? 'text-red-400' : 'text-zinc-300'}`}
          >
            {label}
          </Text>
        </View>
        {isChosen && <Icon name="check" size={16} color="#818cf8" />}
      </Pressable>
      <View className="mt-3 flex-row flex-wrap gap-2">
        {isUsable && (
          <VoiceAction
            icon={isSampleOn ? 'control-pause' : 'control-play'}
            label={isSampleOn ? 'Stop' : 'Play a sample'}
            voiceName={name}
            isBusy={isSampleWaiting}
            onPress={onToggleSample}
          />
        )}
        {isInstalling ? (
          <VoiceAction
            icon="close"
            label="Cancel"
            voiceName={name}
            onPress={onCancelDownload}
          />
        ) : (
          !isComplete && (
            <VoiceAction
              icon="cloud-download"
              label="Download"
              voiceName={name}
              onPress={onDownload}
            />
          )
        )}
        {isUsable && !isInstalling && (
          <VoiceAction
            icon="trash"
            label="Delete"
            voiceName={name}
            onPress={onDelete}
          />
        )}
      </View>
    </View>
  );
}
