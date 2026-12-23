import Icon from '@expo/vector-icons/SimpleLineIcons';
import { Pressable } from 'react-native';
import { useInboxLayoutStore } from '@/src/shared/store/inboxLayoutStore';

/** Switches the inbox between tiles and the plain list. */
export default function InboxLayoutToggle() {
  const layout = useInboxLayoutStore((s) => s.layout);
  const toggleLayout = useInboxLayoutStore((s) => s.toggleLayout);

  return (
    <Pressable
      onPress={toggleLayout}
      hitSlop={12}
      accessibilityRole="button"
      accessibilityLabel={layout === 'tiles' ? 'Show as list' : 'Show as tiles'}
    >
      <Icon
        name={layout === 'tiles' ? 'list' : 'grid'}
        size={18}
        color="#818cf8"
      />
    </Pressable>
  );
}
