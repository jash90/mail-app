import Icon from '@expo/vector-icons/SimpleLineIcons';
import { memo } from 'react';
import { Pressable, Text, View, useWindowDimensions } from 'react-native';
import { threadToEmailProps } from '@/src/shared/services/threadTransform';
import type { EmailThread } from '@/src/shared/types';
import type { TileSize } from '../services/tileSize';

interface EmailTileProps {
  thread: EmailThread;
  size: TileSize;
  onPress: (id: string) => void;
  onLongPress: (id: string) => void;
  isSelected: boolean;
  isSelectionMode: boolean;
}

/** From this system text size on, names may wrap instead of being cut off. */
const LARGE_TEXT_SCALE = 1.3;

/** Big names are readable already, so they grow less with the system text size. */
const MAX_NAME_SCALE = { hero: 1.3, wide: 1.4, compact: 1.6 } as const;

const TILE_STYLES = {
  hero: {
    tile: 'min-h-[172px] rounded-3xl bg-indigo-800 px-5 py-4',
    name: 'text-[30px]',
    subject: 'text-lg text-white',
    snippet: 'text-[15px] text-indigo-100',
    snippetLines: 4,
    detail: 'text-indigo-100',
    dot: 'bg-white',
  },
  wide: {
    tile: 'min-h-[124px] rounded-[20px] bg-zinc-800 px-4 py-3',
    name: 'text-[25px]',
    subject: 'text-base text-zinc-200',
    snippet: 'text-sm text-zinc-300',
    snippetLines: 2,
    detail: 'text-zinc-300',
    dot: 'bg-indigo-400',
  },
  compact: {
    tile: 'min-h-[116px] rounded-[18px] bg-zinc-900 px-4 py-3',
    name: 'text-[21px]',
    subject: 'text-[15px] text-zinc-200',
    snippet: 'text-sm text-zinc-400',
    snippetLines: 2,
    detail: 'text-zinc-400',
    dot: 'bg-indigo-400',
  },
  medium: {
    tile: 'min-h-[124px] rounded-2xl bg-zinc-900 px-3 py-3',
    name: 'text-lg',
    subject: 'text-[15px] text-zinc-200',
    snippet: 'text-[13px] text-zinc-400',
    snippetLines: 2,
    detail: 'text-zinc-400',
    dot: 'bg-indigo-400',
  },
  small: {
    tile: 'min-h-[58px] justify-center rounded-xl bg-zinc-900/60 px-3 py-2',
    name: 'text-sm',
    subject: 'text-[13px] text-zinc-400',
    snippet: '',
    snippetLines: 0,
    detail: 'text-zinc-400',
    dot: 'bg-indigo-400',
  },
} as const;

const EmailTile = ({
  thread,
  size,
  onPress,
  onLongPress,
  isSelected,
  isSelectionMode,
}: EmailTileProps) => {
  const { fontScale } = useWindowDimensions();
  const item = threadToEmailProps(thread, undefined);
  const styles = TILE_STYLES[size];
  const isSmall = size === 'small';
  const isHalfWidth = isSmall || size === 'medium';
  const badge = item.isNewsletter ? 'NL' : item.isAutoReply ? 'Auto' : null;

  return (
    <Pressable
      className={`flex-1 border-2 ${styles.tile} ${isSelected ? 'border-indigo-400' : 'border-transparent'}`}
      onPress={() => onPress(thread.id)}
      onLongPress={() => onLongPress(thread.id)}
      accessibilityRole="button"
      accessibilityState={{ selected: isSelected }}
      accessibilityLabel={`${item.name}, ${item.subject}${item.isUnread ? ', unread' : ''}, ${item.sentAt}`}
    >
      <View className="flex-row items-center gap-1.5">
        {isSelectionMode ? (
          <View
            className={`h-5 w-5 items-center justify-center rounded-full border-2 ${isSelected ? 'border-indigo-400 bg-indigo-500' : 'border-zinc-400'}`}
          >
            {isSelected && <Icon name="check" size={10} color="white" />}
          </View>
        ) : (
          item.isUnread && (
            <View className={`h-2 w-2 rounded-full ${styles.dot}`} />
          )
        )}
        <Text
          className={`flex-1 ${styles.name} ${item.isUnread ? 'font-bold text-white' : 'font-medium text-zinc-200'}`}
          numberOfLines={fontScale >= LARGE_TEXT_SCALE ? 2 : 1}
          maxFontSizeMultiplier={isHalfWidth ? undefined : MAX_NAME_SCALE[size]}
        >
          {item.name}
        </Text>
        {badge && !isHalfWidth && (
          <Text className={`text-[11px] font-semibold ${styles.detail}`}>
            {badge}
          </Text>
        )}
        {!isHalfWidth && (
          <Text className={`text-xs ${styles.detail}`}>{item.sentAt}</Text>
        )}
      </View>
      <Text
        className={`${styles.subject} ${item.isUnread && !isSmall ? 'font-semibold' : ''}`}
        numberOfLines={size === 'hero' ? 2 : 1}
      >
        {item.subject}
      </Text>
      {styles.snippetLines > 0 && (
        <Text
          className={`mt-1 ${styles.snippet}`}
          numberOfLines={styles.snippetLines}
        >
          {item.snippet}
        </Text>
      )}
    </Pressable>
  );
};

export default memo(EmailTile);
