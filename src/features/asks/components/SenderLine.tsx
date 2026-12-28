import Icon from '@expo/vector-icons/SimpleLineIcons';
import { Pressable, Text, View } from 'react-native';
import type { MailSender } from '../services/senderList';

interface SenderLineProps {
  sender: MailSender;
  onOpen: () => void;
  onDelete: () => void;
}

export default function SenderLine({
  sender: { name, email, total },
  onOpen,
  onDelete,
}: SenderLineProps) {
  return (
    <View className="flex-row items-center border-t border-zinc-800 pl-4">
      <Pressable
        className="min-h-14 flex-1 flex-row items-center gap-3"
        onPress={onOpen}
        accessibilityRole="button"
        accessibilityLabel={`${name}, ${total}`}
      >
        <View className="flex-1">
          <Text
            className="text-base font-semibold text-white"
            numberOfLines={1}
          >
            {name}
          </Text>
          {/* One company often writes from several addresses */}
          {email !== name && (
            <Text className="text-xs text-zinc-400" numberOfLines={1}>
              {email}
            </Text>
          )}
        </View>
        <Text className="text-base text-zinc-300">{total}</Text>
      </Pressable>
      <Pressable
        className="h-14 w-14 items-center justify-center"
        onPress={onDelete}
        accessibilityRole="button"
        accessibilityLabel={`Delete mail from ${name}`}
      >
        <Icon name="trash" size={17} color="#fca5a5" />
      </Pressable>
    </View>
  );
}
