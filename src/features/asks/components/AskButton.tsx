import { Pressable, Text } from 'react-native';

interface AskButtonProps {
  label: string;
  onPress: () => void;
  isPrimary?: boolean;
}

export default function AskButton({
  label,
  onPress,
  isPrimary,
}: AskButtonProps) {
  return (
    <Pressable
      className={`min-h-11 items-center justify-center rounded-full px-4 ${isPrimary ? 'bg-white' : 'bg-zinc-800'}`}
      onPress={onPress}
      accessibilityRole="button"
    >
      <Text
        className={`text-sm font-semibold ${isPrimary ? 'text-black' : 'text-white'}`}
      >
        {label}
      </Text>
    </Pressable>
  );
}
