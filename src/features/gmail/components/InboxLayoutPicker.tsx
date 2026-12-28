import { OptionSheet } from '@/src/shared/components/OptionSheet';
import { useInboxLayoutStore } from '@/src/shared/store/inboxLayoutStore';
import Icon from '@expo/vector-icons/SimpleLineIcons';
import { useState } from 'react';
import { Pressable } from 'react-native';
import { INBOX_LAYOUTS } from '../services/inboxLayouts';

/** Chooses how the inbox is shown. The icon is that of the current layout. */
export default function InboxLayoutPicker() {
  const [isOpen, setIsOpen] = useState(false);
  const layout = useInboxLayoutStore((s) => s.layout);
  const setLayout = useInboxLayoutStore((s) => s.setLayout);
  const current = INBOX_LAYOUTS.find(({ id }) => id === layout);

  return (
    <>
      <Pressable
        onPress={() => setIsOpen(true)}
        hitSlop={12}
        accessibilityRole="button"
        accessibilityLabel={`Change view, now ${current?.name}`}
      >
        <Icon name={current?.icon ?? 'grid'} size={18} color="#818cf8" />
      </Pressable>
      <OptionSheet
        isOpen={isOpen}
        title="Show inbox as"
        options={INBOX_LAYOUTS}
        selectedId={layout}
        onSelect={setLayout}
        onClose={() => setIsOpen(false)}
      />
    </>
  );
}
