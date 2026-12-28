import Icon from '@expo/vector-icons/SimpleLineIcons';
import type { ReactNode } from 'react';
import { View } from 'react-native';
import Swipeable from 'react-native-gesture-handler/ReanimatedSwipeable';

interface SwipeToDeleteProps {
  onDelete: () => void;
  children: ReactNode;
}

/** Swiping the row to the left deletes it. */
export default function SwipeToDelete({
  onDelete,
  children,
}: SwipeToDeleteProps) {
  return (
    <Swipeable
      friction={1.5}
      rightThreshold={60}
      renderRightActions={() => (
        <View className="w-24 items-center justify-center bg-red-600">
          <Icon name="trash" size={20} color="white" />
        </View>
      )}
      onSwipeableWillOpen={onDelete}
    >
      <View className="bg-black">{children}</View>
    </Swipeable>
  );
}
