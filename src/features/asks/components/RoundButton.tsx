import Icon from '@expo/vector-icons/SimpleLineIcons';
import type { ComponentProps } from 'react';
import { Pressable } from 'react-native';

interface RoundButtonProps {
  icon: ComponentProps<typeof Icon>['name'];
  label: string;
  onPress: () => void;
}

export default function RoundButton({
  icon,
  label,
  onPress,
}: RoundButtonProps) {
  return (
    <Pressable
      className="h-12 w-12 items-center justify-center rounded-full bg-white/15"
      onPress={onPress}
      accessibilityRole="button"
      accessibilityLabel={label}
    >
      <Icon name={icon} size={18} color="white" />
    </Pressable>
  );
}
