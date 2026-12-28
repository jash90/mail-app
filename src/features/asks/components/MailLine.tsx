import Icon from '@expo/vector-icons/SimpleLineIcons';
import { memo } from 'react';
import { Pressable, Text, View } from 'react-native';

interface MailLineProps {
  sender: string;
  subject: string;
  time: string;
  isUnread?: boolean;
  needsUser?: boolean;
  /** Below the line of its sender, which is not repeated. */
  isNested?: boolean;
  /** How many mails are behind the line, when it stands for several. */
  count?: number;
  isOpen?: boolean;
  onPress: () => void;
  onLongPress: () => void;
  onDelete: () => void;
}

/** One mail in the list, or several of one sender. */
function MailLine({
  sender,
  subject,
  time,
  isUnread,
  needsUser,
  isNested,
  count,
  isOpen,
  onPress,
  onLongPress,
  onDelete,
}: MailLineProps) {
  return (
    <View
      className={`flex-row items-center border-t border-zinc-900 pr-2 ${isNested ? 'pl-9' : 'pl-5'}`}
    >
      <Pressable
        className="min-h-14 flex-1 justify-center py-1.5"
        onPress={onPress}
        onLongPress={onLongPress}
        accessibilityRole="button"
        accessibilityState={count ? { expanded: isOpen } : undefined}
      >
        {!isNested && (
          <View className="flex-row items-center gap-2">
            {needsUser && (
              <View className="h-2 w-2 rounded-full bg-indigo-400" />
            )}
            <Text
              className={`shrink text-base ${isUnread || needsUser ? 'font-bold text-white' : 'font-medium text-zinc-300'}`}
              numberOfLines={1}
            >
              {sender}
            </Text>
            {count && (
              <Text className="rounded-lg bg-zinc-800 px-2 text-xs font-bold text-white">
                {count}
              </Text>
            )}
            <Text className="ml-auto text-xs text-zinc-400">{time}</Text>
          </View>
        )}
        <Text
          className={`text-sm ${isNested && isUnread ? 'text-white' : 'text-zinc-400'}`}
          numberOfLines={1}
        >
          {subject}
        </Text>
      </Pressable>
      <Pressable
        className="h-12 w-12 items-center justify-center"
        onPress={onDelete}
        accessibilityRole="button"
        accessibilityLabel={
          count ? `Delete ${count} from ${sender}` : `Delete ${subject}`
        }
      >
        <Icon name="trash" size={16} color="#a1a1aa" />
      </Pressable>
    </View>
  );
}

export default memo(MailLine);
