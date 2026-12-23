import { View } from 'react-native';
import type { EmailThread } from '@/src/shared/types';
import type { TileRow } from '../services/tileLayout';
import type { TileSize } from '../services/tileSize';
import EmailTile from './EmailTile';

interface InboxTileRowProps {
  row: TileRow;
  sizeOf: (thread: EmailThread) => TileSize;
  onPress: (id: string) => void;
  onLongPress: (id: string) => void;
  selectedIds: Set<string>;
  isSelectionMode: boolean;
}

export default function InboxTileRow({
  row,
  sizeOf,
  selectedIds,
  ...tileProps
}: InboxTileRowProps) {
  const renderTile = (thread: EmailThread) => (
    <EmailTile
      key={thread.id}
      thread={thread}
      size={sizeOf(thread)}
      isSelected={selectedIds.has(thread.id)}
      {...tileProps}
    />
  );

  if (row.kind === 'split') {
    const [medium, ...smalls] = row.threads;
    return (
      <View className="mb-2 flex-row gap-2">
        {/* The wrapper keeps both columns equal despite the tile's padding */}
        <View className="flex-1">{renderTile(medium!)}</View>
        <View className="flex-1 gap-2">{smalls.map(renderTile)}</View>
      </View>
    );
  }

  return (
    <View className="mb-2 flex-row gap-2">{row.threads.map(renderTile)}</View>
  );
}
