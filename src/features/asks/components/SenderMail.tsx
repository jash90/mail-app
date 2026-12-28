import type { EmailThread } from '@/src/shared/types';
import { FlashList } from '@shopify/flash-list';
import { Pressable, Text, View } from 'react-native';
import { formatMailDay } from '../services/mailDay';
import AskButton from './AskButton';

const LINE_HEIGHT = 52;
const MAX_LINES = 7;

interface SenderMailProps {
  threads: EmailThread[];
  /** Whether a mail needs the user or is worth keeping. */
  isKept: (thread: EmailThread) => boolean;
  onOpenMail: (id: string) => void;
  onDelete: (threads: EmailThread[]) => void;
}

/** All mail of the inbox from one address. */
export default function SenderMail({
  threads,
  isKept,
  onOpenMail,
  onDelete,
}: SenderMailProps) {
  const now = new Date();
  const loose = threads.filter((thread) => !isKept(thread));
  const isMixed = loose.length > 0 && loose.length < threads.length;

  return (
    <>
      <View
        style={{ height: Math.min(threads.length, MAX_LINES) * LINE_HEIGHT }}
      >
        <FlashList
          data={threads}
          keyExtractor={(thread) => thread.id}
          renderItem={({ item }) => (
            <Pressable
              className="flex-row items-center gap-3 border-t border-zinc-800 px-4"
              style={{ height: LINE_HEIGHT }}
              onPress={() => onOpenMail(item.id)}
              accessibilityRole="button"
            >
              <Text
                className={`flex-1 text-base ${isKept(item) ? 'font-bold text-white' : 'text-zinc-300'}`}
                numberOfLines={1}
              >
                {item.subject}
              </Text>
              <Text className="text-xs text-zinc-400">
                {formatMailDay(new Date(item.last_message_at), now)}
              </Text>
            </Pressable>
          )}
        />
      </View>
      <View className="gap-2 px-2 pt-3">
        {isMixed && (
          <AskButton
            label={`Delete ${loose.length}, keep ${threads.length - loose.length} in bold`}
            onPress={() => onDelete(loose)}
            isPrimary
          />
        )}
        <AskButton
          label={threads.length > 1 ? `Delete all ${threads.length}` : 'Delete'}
          onPress={() => onDelete(threads)}
          isPrimary={!isMixed}
        />
      </View>
    </>
  );
}
