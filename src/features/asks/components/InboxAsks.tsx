import { ListSkeleton } from '@/src/shared/components/skeletons';
import type { EmailThread } from '@/src/shared/types';
import {
  FlashList,
  type FlashListProps,
  type FlashListRef,
} from '@shopify/flash-list';
import { useQueryClient } from '@tanstack/react-query';
import { useCallback, useMemo, useRef, useState } from 'react';
import {
  Alert,
  Text,
  View,
  type NativeScrollEvent,
  type NativeSyntheticEvent,
} from 'react-native';
import { GestureHandlerRootView } from 'react-native-gesture-handler';
import { useAskChecks } from '../hooks/useAskChecks';
import { useAskChoice } from '../hooks/useAskChoice';
import { getAsksKey, useAsks } from '../hooks/useAsks';
import { useMailSenders } from '../hooks/useMailSenders';
import { useMatterOrder } from '../hooks/useMatterOrder';
import { useSenderTrash } from '../hooks/useSenderTrash';
import { useTrash } from '../hooks/useTrash';
import { useUndoNotice } from '../hooks/useUndoNotice';
import { getAskSections, needsCheck } from '../services/askSections';
import { isKeepsake, withoutKeepsakes } from '../services/keepsake';
import { buildMailRows, type MailRow } from '../services/mailRows';
import { buildMatterCards } from '../services/matterCards';
import { getProofs } from '../services/proofMail';
import { getSender, getSenderName } from '../services/sender';
import AllMailBar from './AllMailBar';
import CheckStatus from './CheckStatus';
import MailLine from './MailLine';
import MatterDeck from './MatterDeck';
import SenderSheet from './SenderSheet';
import SwipeToDelete from './SwipeToDelete';
import UndoBar from './UndoBar';

type Row = MailRow | { kind: 'bar'; key: 'bar' };

/** Scrolled this far, the deck is out of sight. */
const DECK_HEIGHT = 340;

interface InboxAsksProps extends Pick<
  FlashListProps<Row>,
  'refreshControl' | 'onEndReached' | 'onEndReachedThreshold'
> {
  accountId: string;
  userName: string;
  userEmail: string;
  /** All loaded threads of the inbox, the newest first. */
  threads: EmailThread[];
  footer: FlashListProps<Row>['ListFooterComponent'];
  /** `queue` holds the threads to go on with. */
  onOpenMail: (id: string, queue?: string[]) => void;
}

/** What needs the user as a deck of cards, with all mail below it. */
export default function InboxAsks({
  accountId,
  userName,
  userEmail,
  threads,
  footer,
  onOpenMail,
  ...listProps
}: InboxAsksProps) {
  const queryClient = useQueryClient();
  const list = useRef<FlashListRef<Row>>(null);
  const [openKeys, setOpenKeys] = useState<ReadonlySet<string>>(new Set());
  const [isDeckAbove, setIsDeckAbove] = useState(false);
  const [isSendersOpen, setIsSendersOpen] = useState(false);
  const [openSender, setOpenSender] = useState<string | null>(null);

  const { data } = useAsks(accountId);
  const { notice, show, undo } = useUndoNotice();
  const { hidden, trash } = useTrash(accountId, show);
  const choose = useAskChoice(accountId, show);

  const pending = useMemo(
    () =>
      data?.threads.filter((t) => needsCheck(t, data.records.get(t.id))) ?? [],
    [data],
  );
  const refresh = useCallback(() => {
    queryClient.invalidateQueries({ queryKey: getAsksKey(accountId) });
  }, [queryClient, accountId]);
  const { isChecking, problem, retry } = useAskChecks(
    pending,
    `${userName} <${userEmail}>`,
    refresh,
  );

  const sections = useMemo(
    () =>
      getAskSections(
        data?.threads.filter(({ id }) => !hidden.has(id)) ?? [],
        data?.records ?? new Map(),
        new Date(),
      ),
    [data, hidden],
  );
  const items = useMemo(() => Object.values(sections.asks).flat(), [sections]);
  const proofs = useMemo(() => getProofs(items, sections), [items, sections]);
  const order = useMatterOrder(accountId, items, proofs, {
    isReady: !!data && pending.length === 0,
  });
  const cards = useMemo(
    () => buildMatterCards(sections, order, new Date()),
    [sections, order],
  );

  const askIds = useMemo(
    () => new Set(cards.flatMap((card) => card.threads.map(({ id }) => id))),
    [cards],
  );
  const isKept = useCallback(
    ({ id, subject }: EmailThread) =>
      askIds.has(id) ||
      sections.records.some((thread) => thread.id === id) ||
      isKeepsake(subject),
    [askIds, sections],
  );
  const needless = useMemo(() => withoutKeepsakes(sections.info), [sections]);
  const { senders, getThreadsFrom } = useMailSenders(
    accountId,
    userEmail,
    hidden,
  );
  const { trashMany, trashSender, trashFromList } = useSenderTrash({
    userEmail,
    senders,
    isKept,
    getThreadsFrom,
    trash,
    onOpenSender: setOpenSender,
  });
  const rows = useMemo<Row[]>(
    () => [
      { kind: 'bar', key: 'bar' },
      ...buildMailRows(
        threads.filter(({ id }) => !hidden.has(id)),
        {
          userEmail,
          openKeys,
          askIds,
          now: new Date(),
        },
      ),
    ],
    [threads, hidden, userEmail, openKeys, askIds],
  );
  const total = senders.reduce((sum, sender) => sum + sender.total, 0);

  const toggle = useCallback((key: string) => {
    setOpenKeys((prev) => {
      const next = new Set(prev);
      if (!next.delete(key)) next.add(key);
      return next;
    });
  }, []);

  const askWhatToDo = useCallback(
    (thread: EmailThread) => {
      const name = getSenderName(thread, userEmail);
      Alert.alert(thread.subject || name, undefined, [
        { text: 'Needs me', onPress: () => choose([thread], 'added') },
        {
          text: `All from ${name}`,
          onPress: () =>
            setOpenSender(getSender(thread, userEmail).email.toLowerCase()),
        },
        { text: 'Cancel', style: 'cancel' },
      ]);
    },
    [choose, userEmail],
  );

  const handleScroll = ({
    nativeEvent,
  }: NativeSyntheticEvent<NativeScrollEvent>) =>
    setIsDeckAbove(nativeEvent.contentOffset.y > DECK_HEIGHT);

  const cardsAbove = isDeckAbove ? cards.length : 0;
  const renderItem = useCallback(
    ({ item: row }: { item: Row }) => {
      switch (row.kind) {
        case 'bar':
          return (
            <AllMailBar
              total={total}
              cardsAbove={cardsAbove}
              onShowCards={() =>
                list.current?.scrollToOffset({ offset: 0, animated: true })
              }
              onShowSenders={() => setIsSendersOpen(true)}
            />
          );
        case 'day':
          return (
            <Text className="px-5 pt-4 pb-1.5 text-sm font-semibold text-zinc-400">
              {row.label}
            </Text>
          );
        case 'bundle': {
          const { threads: sent, key, name, time, isOpen } = row;
          return (
            <SwipeToDelete key={key} onDelete={() => trashFromList(sent)}>
              <MailLine
                sender={name}
                subject={sent[0]!.subject}
                time={time}
                isUnread={sent.some((thread) => !thread.is_read)}
                count={sent.length}
                isOpen={isOpen}
                onPress={() => toggle(key)}
                onLongPress={() => askWhatToDo(sent[0]!)}
                onDelete={() => trashFromList(sent)}
              />
            </SwipeToDelete>
          );
        }
        case 'mail': {
          const { thread, name, time, needsUser, isNested } = row;
          return (
            <SwipeToDelete
              key={thread.id}
              onDelete={() => trashFromList([thread])}
            >
              <MailLine
                sender={name}
                subject={thread.subject}
                time={time}
                isUnread={!thread.is_read}
                needsUser={needsUser}
                isNested={isNested}
                onPress={() => onOpenMail(thread.id)}
                onLongPress={() => askWhatToDo(thread)}
                onDelete={() => trashFromList([thread])}
              />
            </SwipeToDelete>
          );
        }
      }
    },
    [total, cardsAbove, toggle, trashFromList, askWhatToDo, onOpenMail],
  );

  if (!data) return <ListSkeleton />;

  const undoBar = notice && <UndoBar notice={notice} onUndo={undo} />;
  const closeSheet = () => {
    setOpenSender(null);
    setIsSendersOpen(false);
  };

  return (
    // The deck and the lines go to the edges of the screen
    <GestureHandlerRootView style={{ flex: 1, marginHorizontal: -16 }}>
      <FlashList
        {...listProps}
        ref={list}
        data={rows}
        keyExtractor={(row) => row.key}
        getItemType={(row) => row.kind}
        renderItem={renderItem}
        stickyHeaderIndices={[0]}
        onScroll={handleScroll}
        // New cards appear at the top, which has to stay in sight
        maintainVisibleContentPosition={{ disabled: true }}
        contentContainerStyle={{ paddingBottom: 96 }}
        ListHeaderComponent={
          <View className="gap-3 pb-2">
            {pending.length > 0 && (
              <View className="px-4">
                <CheckStatus
                  checked={data.threads.length - pending.length}
                  total={data.threads.length}
                  isChecking={isChecking}
                  problem={problem}
                  onRetry={retry}
                />
              </View>
            )}
            {cards.length > 0 ? (
              <MatterDeck
                cards={cards}
                userEmail={userEmail}
                onOpen={(card) =>
                  onOpenMail(
                    card.id,
                    cards.map(({ id }) => id),
                  )
                }
                onDone={(mails) => choose(mails, 'done')}
                onDismiss={(mails) => choose(mails, 'dismissed')}
                onDelete={trash}
              />
            ) : (
              // Only true once every thread has been read
              pending.length === 0 && (
                <Text className="px-5 py-10 text-4xl font-bold text-white">
                  Nothing needs you.
                </Text>
              )
            )}
          </View>
        }
        ListFooterComponent={footer}
      />
      {undoBar && !isSendersOpen && openSender === null && (
        // Leaves room for the compose button
        <View className="absolute right-24 bottom-3 left-4">{undoBar}</View>
      )}
      <SenderSheet
        isPickerOpen={isSendersOpen}
        openSender={openSender}
        senders={senders}
        infoCount={needless.length}
        isKept={isKept}
        getThreadsFrom={getThreadsFrom}
        notice={undoBar}
        onOpenSender={setOpenSender}
        onOpenMail={(id) => {
          closeSheet();
          onOpenMail(id);
        }}
        onDelete={trashMany}
        onDeleteSender={trashSender}
        onDeleteInfo={() => trashMany(needless)}
        onClose={closeSheet}
      />
    </GestureHandlerRootView>
  );
}
