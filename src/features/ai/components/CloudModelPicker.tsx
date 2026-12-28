import { OptionSheet } from '@/src/shared/components/OptionSheet';
import { useAiSettingsStore } from '@/src/shared/store/aiSettingsStore';
import Icon from '@expo/vector-icons/SimpleLineIcons';
import { useState } from 'react';
import { Pressable, Text, View } from 'react-native';
import { CLOUD_MODELS, resolveCloudModel } from '../services/cloudModels';

/** The settings row that shows the AI model in use and lets the user change it. */
export function CloudModelPicker() {
  const [isOpen, setIsOpen] = useState(false);
  const { id, name } = resolveCloudModel(
    useAiSettingsStore((s) => s.cloudModelId),
  );
  const setCloudModelId = useAiSettingsStore((s) => s.setCloudModelId);

  return (
    <>
      <Pressable
        className="flex-row items-center justify-between rounded-xl bg-zinc-900 px-4 py-3.5"
        onPress={() => setIsOpen(true)}
        accessibilityRole="button"
        accessibilityLabel={`AI Model, now ${name}`}
      >
        <View className="flex-row items-center gap-3">
          <Icon name="magic-wand" size={18} color="#a1a1aa" />
          <Text className="text-base text-white">AI Model</Text>
        </View>
        <View className="shrink flex-row items-center gap-3 pl-4">
          <Text className="shrink text-base text-zinc-400" numberOfLines={1}>
            {name}
          </Text>
          <Icon name="arrow-right" size={14} color="#52525b" />
        </View>
      </Pressable>
      <OptionSheet
        isOpen={isOpen}
        title="AI model"
        hint="Reads new mail, writes summaries and drafts. Mail it has already read is not read again."
        options={CLOUD_MODELS}
        selectedId={id}
        onSelect={setCloudModelId}
        onClose={() => setIsOpen(false)}
      />
    </>
  );
}
