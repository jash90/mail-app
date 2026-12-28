import { FlashList } from '@shopify/flash-list';
import { useWindowDimensions, View } from 'react-native';
import type { MailSender } from '../services/senderList';
import AskButton from './AskButton';
import SenderLine from './SenderLine';

interface SenderPickerProps {
  senders: MailSender[];
  /** Recent mail that asks for nothing and is not worth keeping. */
  infoCount: number;
  onOpenSender: (email: string) => void;
  onDeleteSender: (email: string) => void;
  onDeleteInfo: () => void;
}

/** Everyone who sent mail to the inbox, the most mail first. */
export default function SenderPicker({
  senders,
  infoCount,
  onOpenSender,
  onDeleteSender,
  onDeleteInfo,
}: SenderPickerProps) {
  const { height } = useWindowDimensions();

  return (
    <>
      <View style={{ height: height * 0.56 }}>
        <FlashList
          data={senders}
          keyExtractor={(sender) => sender.email}
          renderItem={({ item }) => (
            <SenderLine
              sender={item}
              onOpen={() => onOpenSender(item.email)}
              onDelete={() => onDeleteSender(item.email)}
            />
          )}
        />
      </View>
      {infoCount > 0 && (
        <View className="px-2 pt-3">
          <AskButton
            label={`Delete ${infoCount} recent that need nothing`}
            onPress={onDeleteInfo}
          />
        </View>
      )}
    </>
  );
}
