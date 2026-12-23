import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import {
  Modal,
  Pressable,
  Text,
  View,
  type TextInputInstance,
} from 'react-native';
import { useRouter } from 'expo-router';
import Icon from '@expo/vector-icons/SimpleLineIcons';
import { useLabels, useSearchThreads } from '@/src/features/gmail';
import { getProvider } from '@/src/features/ai';
import type { SearchParams } from '@/src/features/search';
import type { EmailLabel } from '@/src/shared/types';
import SearchInput from './SearchInput';
import SearchFilters from './SearchFilters';
import SearchResults from './SearchResults';
import { useSearchFilters } from './useSearchFilters';

interface SearchModalProps {
  visible: boolean;
  onClose: () => void;
  accountId: string;
  importanceMap?: Map<string, number>;
}

export default function SearchModal({
  visible,
  onClose,
  accountId,
  importanceMap,
}: SearchModalProps) {
  const router = useRouter();
  const inputRef = useRef<TextInputInstance>(null);

  // Query state with debounce
  const [query, setQuery] = useState('');
  const [debouncedQuery, setDebouncedQuery] = useState('');
  const debounceRef = useRef<ReturnType<typeof setTimeout>>(undefined);

  useEffect(() => {
    debounceRef.current = setTimeout(() => setDebouncedQuery(query), 300);
    return () => clearTimeout(debounceRef.current);
  }, [query]);

  // Filters
  const {
    filters,
    toggleFilter,
    setTimeRange,
    toggleLabel,
    resetFilters,
    activeFilterCount,
  } = useSearchFilters();
  const [filtersExpanded, setFiltersExpanded] = useState(true);

  // Build search params
  const searchParams = useMemo<SearchParams>(
    () => ({ query: debouncedQuery, filters, importanceMap }),
    [debouncedQuery, filters, importanceMap],
  );

  const {
    results,
    showBestFirst,
    isSearchingGmail,
    isGmailUnavailable,
    isGmailIncomplete,
  } = useSearchThreads(accountId, searchParams, (messages) =>
    getProvider().generate(
      messages as {
        role: 'system' | 'user' | 'assistant';
        content: string;
      }[],
    ),
  );
  const { data: labelList } = useLabels(accountId) as {
    data: EmailLabel[] | undefined;
  };

  // Reset state when modal opens/closes
  useEffect(() => {
    if (visible) {
      setFiltersExpanded(true);
      setTimeout(() => inputRef.current?.focus(), 100);
    } else {
      setQuery('');
      setDebouncedQuery('');
      resetFilters();
      setFiltersExpanded(true);
    }
  }, [visible, resetFilters]);

  // Auto-collapse filters when user types >= 3 chars, re-expand when cleared
  useEffect(() => {
    setFiltersExpanded(query.length < 3);
  }, [query]);

  const handleThreadPress = useCallback(
    (id: string) => {
      onClose();
      router.push({ pathname: '/thread/[id]', params: { id } });
    },
    [onClose, router],
  );

  const hasQuery = debouncedQuery.length >= 3;

  return (
    <Modal
      visible={visible}
      animationType="slide"
      presentationStyle="fullScreen"
      onRequestClose={onClose}
    >
      <View className="flex-1 bg-black px-4 pt-14">
        {/* Header */}
        <View className="mb-4 flex-row items-center justify-between">
          <Pressable onPress={onClose} hitSlop={12}>
            <Icon name="close" size={20} color="white" />
          </Pressable>
          <Text className="text-lg font-semibold text-white">Search</Text>
          <View className="w-5" />
        </View>

        <SearchInput ref={inputRef} value={query} onChangeText={setQuery} />

        <SearchFilters
          filters={filters}
          expanded={filtersExpanded}
          onToggleExpanded={() => setFiltersExpanded((v) => !v)}
          activeFilterCount={activeFilterCount}
          labelList={labelList}
          onToggleFilter={toggleFilter}
          onSetTimeRange={setTimeRange}
          onToggleLabel={toggleLabel}
        />

        <View className="flex-1">
          <SearchResults
            results={results}
            hasQuery={hasQuery}
            isSearchingGmail={isSearchingGmail}
            isGmailUnavailable={isGmailUnavailable}
            isGmailIncomplete={isGmailIncomplete}
            showBestFirst={showBestFirst}
            importanceMap={importanceMap}
            onThreadPress={handleThreadPress}
          />
        </View>
      </View>
    </Modal>
  );
}
