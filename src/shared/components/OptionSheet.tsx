import Icon from '@expo/vector-icons/SimpleLineIcons';
import type { ComponentProps } from 'react';
import { Pressable, Text, View } from 'react-native';
import { BottomSheet } from './BottomSheet';

interface Option<Id extends string> {
  id: Id;
  name: string;
  description: string;
  icon?: ComponentProps<typeof Icon>['name'];
}

interface OptionSheetProps<Id extends string> {
  isOpen: boolean;
  title: string;
  hint?: string;
  options: Option<Id>[];
  selectedId: Id;
  onSelect: (id: Id) => void;
  onClose: () => void;
}

/** A sheet from the bottom of the screen to choose one of a few options. */
export function OptionSheet<Id extends string>({
  isOpen,
  title,
  hint,
  options,
  selectedId,
  onSelect,
  onClose,
}: OptionSheetProps<Id>) {
  return (
    <BottomSheet isOpen={isOpen} title={title} hint={hint} onClose={onClose}>
      {options.map(({ id, icon, name, description }) => {
        const isActive = id === selectedId;
        return (
          <Pressable
            key={id}
            className={`flex-row items-center gap-4 rounded-xl px-4 py-3 ${isActive ? 'bg-indigo-500/20' : ''}`}
            onPress={() => {
              onSelect(id);
              onClose();
            }}
            accessibilityRole="button"
            accessibilityState={{ selected: isActive }}
          >
            {icon && (
              <Icon
                name={icon}
                size={18}
                color={isActive ? '#818cf8' : '#a1a1aa'}
              />
            )}
            <View className="flex-1">
              <Text
                className={`text-base font-semibold ${isActive ? 'text-indigo-400' : 'text-white'}`}
              >
                {name}
              </Text>
              <Text className="text-sm text-zinc-400">{description}</Text>
            </View>
            {isActive && !icon && (
              <Icon name="check" size={16} color="#818cf8" />
            )}
          </Pressable>
        );
      })}
    </BottomSheet>
  );
}
