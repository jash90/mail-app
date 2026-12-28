import { Pressable, Text, View } from 'react-native';
import type { UndoNotice } from '../hooks/useUndoNotice';

interface UndoBarProps {
  notice: UndoNotice;
  onUndo: () => void;
}

/** Says what just happened, and offers the way back and the next step. */
export default function UndoBar({
  notice: { message, undo, more },
  onUndo,
}: UndoBarProps) {
  return (
    <View
      className="rounded-2xl bg-zinc-200 pl-4"
      accessibilityLiveRegion="polite"
    >
      <View className="min-h-13 flex-row items-center">
        <Text className="flex-1 text-sm text-zinc-900">{message}</Text>
        {undo && (
          <Pressable
            className="min-h-13 justify-center px-4"
            onPress={onUndo}
            accessibilityRole="button"
          >
            <Text className="text-sm font-bold text-indigo-800">Undo</Text>
          </Pressable>
        )}
      </View>
      {more && (
        <Pressable
          className="min-h-13 justify-center border-t border-zinc-300 pr-4"
          onPress={more.onPress}
          accessibilityRole="button"
        >
          <Text className="text-sm font-bold text-red-700" numberOfLines={1}>
            {more.label}
          </Text>
        </Pressable>
      )}
    </View>
  );
}
