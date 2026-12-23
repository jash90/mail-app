import { FlashList, type FlashListProps } from '@shopify/flash-list';
import { useCallback } from 'react';
import type { EmailThread } from '@/src/shared/types';
import type { TileRow } from '../services/tileLayout';
import type { TileSize } from '../services/tileSize';
import InboxTileRow from './InboxTileRow';

interface InboxTilesProps extends Pick<
  FlashListProps<TileRow>,
  | 'refreshControl'
  | 'onEndReached'
  | 'onEndReachedThreshold'
  | 'ListFooterComponent'
> {
  rows: TileRow[];
  sizeOf: (thread: EmailThread) => TileSize;
  onPress: (id: string) => void;
  onLongPress: (id: string) => void;
  selectedIds: Set<string>;
  isSelectionMode: boolean;
}

/** The inbox as tiles: the more you read a sender, the bigger their mail. */
export default function InboxTiles({
  rows,
  sizeOf,
  onPress,
  onLongPress,
  selectedIds,
  isSelectionMode,
  ...listProps
}: InboxTilesProps) {
  const renderItem = useCallback(
    ({ item }: { item: TileRow }) => (
      <InboxTileRow
        row={item}
        sizeOf={sizeOf}
        onPress={onPress}
        onLongPress={onLongPress}
        selectedIds={selectedIds}
        isSelectionMode={isSelectionMode}
      />
    ),
    [sizeOf, onPress, onLongPress, selectedIds, isSelectionMode],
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
