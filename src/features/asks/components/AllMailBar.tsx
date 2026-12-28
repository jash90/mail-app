import Icon from '@expo/vector-icons/SimpleLineIcons';
import { Pressable, Text, View } from 'react-native';
import AskButton from './AskButton';

interface AllMailBarProps {
  total: number;
  /** How many cards are out of sight above. */
  cardsAbove: number;
  onShowCards: () => void;
  onShowSenders: () => void;
}

/** The heading of the list, which stays in sight while it scrolls. */
export default function AllMailBar({
  total,
  cardsAbove,
  onShowCards,
  onShowSenders,
}: AllMailBarProps) {
  return (
    <View className="flex-row items-center justify-between gap-2 bg-black px-5 py-2">
      <Text className="shrink text-xl font-bold text-white" numberOfLines={1}>
        All mail <Text className="font-normal text-zinc-400">{total}</Text>
      </Text>
      <View className="flex-row gap-2">
        {cardsAbove > 0 && (
          <Pressable
            className="min-h-11 flex-row items-center gap-2 rounded-full bg-indigo-700 px-4"
            onPress={onShowCards}
            accessibilityRole="button"
            accessibilityLabel={`Back to ${cardsAbove} that need you`}
          >
            <Icon name="arrow-up" size={12} color="white" />
            <Text className="text-sm font-bold text-white">{cardsAbove}</Text>
          </Pressable>
        )}
        <AskButton label="Delete by sender" onPress={onShowSenders} />
      </View>
    </View>
  );
}
