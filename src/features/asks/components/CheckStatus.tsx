import { ActivityIndicator, Text, View } from 'react-native';
import AskButton from './AskButton';

interface CheckStatusProps {
  checked: number;
  total: number;
  isChecking: boolean;
  /** Why the last request failed. */
  problem: string | null;
  onRetry: () => void;
}

/** How much of the mail the AI has read. Hidden once it has read everything. */
export default function CheckStatus({
  checked,
  total,
  isChecking,
  problem,
  onRetry,
}: CheckStatusProps) {
  if (checked >= total) return null;

  return (
    <View className="mt-2 rounded-2xl bg-zinc-900 px-4 py-3">
      <View className="min-h-8 flex-row items-center gap-3">
        {isChecking && <ActivityIndicator color="#818cf8" />}
        <Text className="flex-1 text-sm text-zinc-200">
          {isChecking ? 'Reading your mail' : 'Stopped reading your mail'}
        </Text>
        <Text
          className="text-base font-bold text-white"
          accessibilityLabel={`${checked} of ${total}`}
        >
          {checked}/{total}
        </Text>
        {!isChecking && <AskButton label="Try again" onPress={onRetry} />}
      </View>
      <View className="mt-2 h-1.5 overflow-hidden rounded-full bg-zinc-700">
        <View
          className="h-full rounded-full bg-indigo-400"
          style={{ width: `${(checked / total) * 100}%` }}
        />
      </View>
      {problem && (
        <Text className="mt-2 text-xs text-red-300">
          {problem}
          {isChecking && ' Trying again shortly.'}
        </Text>
      )}
    </View>
  );
}
