import { Pressable, Text, View } from 'react-native';
import type { MatterCard as Card } from '../services/matterCards';
import RoundButton from './RoundButton';

interface MatterCardProps {
  card: Card;
  sender: string;
  width: number;
  onOpen: () => void;
  onDone: () => void;
  onDismiss: () => void;
  onDelete: () => void;
}

/** One matter that needs the user, with the words of its newest mail. */
export default function MatterCard({
  card: { title, effect, due, body, threads, isUrgent, isUnsure, settledBy },
  sender,
  width,
  onOpen,
  onDone,
  onDismiss,
  onDelete,
}: MatterCardProps) {
  const softText = isUrgent ? 'text-indigo-100' : 'text-zinc-300';

  return (
    <View
      className={`min-h-72 rounded-3xl p-5 pb-4 ${isUrgent ? 'bg-indigo-800' : 'bg-zinc-800'}`}
      style={{ width }}
    >
      <Pressable
        className="flex-1 gap-2"
        onPress={onOpen}
        accessibilityRole="button"
      >
        <View className="flex-row justify-between gap-3">
          <Text className={`shrink text-sm ${softText}`} numberOfLines={1}>
            {sender}
            {threads.length > 1 && ` · ${threads.length} mails`}
          </Text>
          <Text className="text-sm font-bold text-white">
            {settledBy ? 'Settled?' : isUnsure ? 'Not sure' : due}
          </Text>
        </View>
        <Text
          className="text-2xl leading-7 font-bold text-white"
          numberOfLines={3}
        >
          {title}
        </Text>
        {settledBy && (
          <Text
            className="text-base font-semibold text-indigo-300"
            numberOfLines={2}
          >
            Later mail: {settledBy}
          </Text>
        )}
        {effect && !settledBy && (
          <Text
            className={`text-base font-semibold ${isUrgent ? 'text-white' : 'text-indigo-300'}`}
            numberOfLines={2}
          >
            {effect}
          </Text>
        )}
        <Text className={`text-sm leading-5 ${softText}`} numberOfLines={5}>
          {body}
        </Text>
      </Pressable>
      <View className="mt-4 flex-row gap-2">
        <Pressable
          className="min-h-12 flex-1 items-center justify-center rounded-full bg-white"
          onPress={onOpen}
          accessibilityRole="button"
        >
          <Text className="text-base font-bold text-black">Open mail</Text>
        </Pressable>
        <RoundButton icon="check" label="Done" onPress={onDone} />
        <RoundButton icon="dislike" label="Not a task" onPress={onDismiss} />
        <RoundButton icon="trash" label="Delete" onPress={onDelete} />
      </View>
    </View>
  );
}
