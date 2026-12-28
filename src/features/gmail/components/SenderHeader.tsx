import type { SenderGroup } from '@/src/shared/db/repositories/threads';
import { formatRelativeDateCoarse } from '@/src/shared/services/formatDate';
import Icon from '@expo/vector-icons/SimpleLineIcons';
import { memo } from 'react';
import { Pressable, Text, View } from 'react-native';
import { fixTextEncoding } from '../helpers';

interface SenderHeaderProps {
  sender: SenderGroup;
  isOpen: boolean;
  onToggle: (email: string) => void;
}

/** A sender in the inbox. Tapping it shows or hides their mail. */
const SenderHeader = ({ sender, isOpen, onToggle }: SenderHeaderProps) => {
  const { email, unreadCount, threadCount } = sender;
  const address = email || 'Unknown sender';
  const name = sender.name ? fixTextEncoding(sender.name) : address;
  const sentAt = formatRelativeDateCoarse(sender.lastMessageAt);

  return (
    <Pressable
      className="w-full flex-row items-center gap-3 border-b border-gray-700 px-1 py-3"
      onPress={() => onToggle(email)}
      accessibilityRole="button"
      accessibilityState={{ expanded: isOpen }}
      accessibilityLabel={`${name}, ${threadCount} ${threadCount === 1 ? 'thread' : 'threads'}, ${unreadCount} unread, ${sentAt}`}
    >
      <Icon
        name={isOpen ? 'arrow-down' : 'arrow-right'}
        size={12}
        color="#a1a1aa"
      />
      <View className="flex-1">
        <Text
          className={`text-base text-white ${unreadCount > 0 ? 'font-bold' : ''}`}
          numberOfLines={1}
        >
          {name}
        </Text>
        {name !== address && (
          <Text className="text-xs text-gray-400" numberOfLines={1}>
            {address}
          </Text>
        )}
      </View>
      {unreadCount > 0 && (
        <View className="rounded-full bg-indigo-500 px-2 py-0.5">
          <Text className="text-xs font-semibold text-white">
            {unreadCount} new
          </Text>
        </View>
      )}
      <View className="items-end">
        <Text className="text-xs font-light text-gray-300">{sentAt}</Text>
        <Text className="text-xs text-gray-400">{threadCount}</Text>
      </View>
    </Pressable>
  );
};

export default memo(SenderHeader);
