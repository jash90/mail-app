import type { EmailThread } from '@/src/shared/types';
import { FlashList, type FlashListProps } from '@shopify/flash-list';
import { useCallback, type ReactElement } from 'react';
import { Pressable, Text, View } from 'react-native';
import type { SenderRow } from '../services/senderRows';
import SenderHeader from './SenderHeader';

interface InboxSendersProps extends Pick<
  FlashListProps<SenderRow>,
  'refreshControl'
> {
  rows: SenderRow[];
  onToggle: (email: string) => void;
  onShowMore: (email: string) => void;
  renderThread: (info: { item: EmailThread }) => ReactElement;
  selectedIds: Set<string>;
}

/** The inbox as a list of senders that open to show their mail. */
export default function InboxSenders({
  rows,
  onToggle,
  onShowMore,
  renderThread,
  selectedIds,
  ...listProps
}: InboxSendersProps) {
  const renderItem = useCallback(
    ({ item }: { item: SenderRow }) => {
      switch (item.kind) {
        case 'sender':
          return (
            <SenderHeader
              sender={item.sender}
              isOpen={item.isOpen}
              onToggle={onToggle}
            />
          );
        case 'thread':
          return (
            <View className="pl-6">{renderThread({ item: item.thread })}</View>
          );
        case 'more':
          return (
            <Pressable
              className="border-b border-gray-700 py-3 pl-7"
              onPress={() => onShowMore(item.email)}
              accessibilityRole="button"
            >
              <Text className="text-sm font-semibold text-indigo-400">
                Show more ({item.hiddenCount} left)
              </Text>
            </Pressable>
          );
      }
    },
    [onToggle, onShowMore, renderThread],
  );

  return (
    <FlashList
      {...listProps}
      data={rows}
      keyExtractor={(row) => row.key}
      getItemType={(row) => row.kind}
      extraData={selectedIds}
      renderItem={renderItem}
    />
  );
}
