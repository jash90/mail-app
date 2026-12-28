import type { ReactNode } from 'react';
import { Modal, Pressable, Text, View } from 'react-native';
import { useSafeAreaInsets } from 'react-native-safe-area-context';

interface BottomSheetProps {
  isOpen: boolean;
  title: string;
  hint?: string;
  onClose: () => void;
  /** Shown above the sheet, such as a message about the last change. */
  notice?: ReactNode;
  children: ReactNode;
}

/** A panel from the bottom of the screen, closed by a tap above it. */
export function BottomSheet({
  isOpen,
  title,
  hint,
  onClose,
  notice,
  children,
}: BottomSheetProps) {
  const { top, bottom } = useSafeAreaInsets();

  return (
    <Modal
      visible={isOpen}
      animationType="slide"
      transparent
      onRequestClose={onClose}
    >
      <View className="flex-1 bg-black/60">
        <Pressable
          className="flex-1"
          style={{ minHeight: top + 64 }}
          onPress={onClose}
          accessibilityRole="button"
          accessibilityLabel="Close"
        />
        <View className="shrink rounded-t-3xl bg-zinc-900 px-3 pt-5">
          <Text className="px-4 pb-2 text-xl font-bold text-white">
            {title}
          </Text>
          {hint && (
            <Text className="px-4 pb-3 text-sm text-zinc-300">{hint}</Text>
          )}
          {children}
          {/* SafeAreaView measures nothing inside a modal on Android */}
          <View style={{ height: bottom + 12 }} />
        </View>
        {notice && (
          <View className="absolute right-0 left-0 px-4" style={{ top }}>
            {notice}
          </View>
        )}
      </View>
    </Modal>
  );
}
