import type { EmailThread } from '@/src/shared/types';
import { useState } from 'react';
import {
  ScrollView,
  Text,
  useWindowDimensions,
  View,
  type NativeScrollEvent,
  type NativeSyntheticEvent,
} from 'react-native';
import type { MatterCard as Card } from '../services/matterCards';
import { getSenderName } from '../services/sender';
import MatterCard from './MatterCard';

const MARGIN = 16;
const GAP = 10;
/** How much of the next card shows that there is more. */
const PEEK = 14;

interface MatterDeckProps {
  cards: Card[];
  userEmail: string;
  onOpen: (card: Card) => void;
  onDone: (threads: EmailThread[]) => void;
  onDismiss: (threads: EmailThread[]) => void;
  onDelete: (threads: EmailThread[]) => void;
}

/** What needs the user, one card at a time, the most serious first. */
export default function MatterDeck({
  cards,
  userEmail,
  onOpen,
  onDone,
  onDismiss,
  onDelete,
}: MatterDeckProps) {
  const { width } = useWindowDimensions();
  const [scrolledTo, setScrolledTo] = useState(0);
  const cardWidth = width - 2 * MARGIN - (cards.length > 1 ? PEEK : 0);
  const step = cardWidth + GAP;
  const current = Math.min(scrolledTo, cards.length - 1);

  const handleScroll = ({
    nativeEvent,
  }: NativeSyntheticEvent<NativeScrollEvent>) =>
    setScrolledTo(Math.max(0, Math.round(nativeEvent.contentOffset.x / step)));

  return (
    <View className="gap-3">
      <ScrollView
        horizontal
        showsHorizontalScrollIndicator={false}
        decelerationRate="fast"
        snapToInterval={step}
        scrollEventThrottle={32}
        onScroll={handleScroll}
        contentContainerStyle={{ paddingHorizontal: MARGIN, gap: GAP }}
      >
        {cards.map((card) => (
          <MatterCard
            key={card.id}
            card={card}
            sender={getSenderName(card.threads[0]!, userEmail)}
            width={cardWidth}
            onOpen={() => onOpen(card)}
            onDone={() => onDone(card.threads)}
            onDismiss={() => onDismiss(card.threads)}
            onDelete={() => onDelete(card.threads)}
          />
        ))}
      </ScrollView>
      <View
        className="flex-row items-center gap-3 px-5"
        accessibilityLabel={`${current + 1} of ${cards.length}`}
        accessible
      >
        <View className="flex-1 flex-row gap-1">
          {cards.map(({ id, isUrgent }, index) => (
            <View
              key={id}
              className={`h-1 flex-1 rounded-full ${index === current ? 'bg-white' : isUrgent ? 'bg-indigo-500' : 'bg-zinc-700'}`}
            />
          ))}
        </View>
        <Text className="text-sm text-zinc-400">
          {current + 1} of {cards.length}
        </Text>
      </View>
    </View>
  );
}
