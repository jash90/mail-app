import { useCallback } from 'react';
import { ActivityIndicator, Pressable, Text, View } from 'react-native';
import { FlashList } from '@shopify/flash-list';
import EmailComponent from '@/src/features/gmail/components/EmailComponent';
import { threadToEmailProps } from '@/src/shared/services/threadTransform';
import type { SearchResult } from '@/src/features/search';

interface SearchResultsProps {
  results: SearchResult[];
  hasQuery: boolean;
  isSearchingGmail: boolean;
  isGmailUnavailable: boolean;
  isGmailIncomplete: boolean;
  showBestFirst?: () => void;
  importanceMap?: Map<string, number>;
  onThreadPress: (id: string) => void;
}

export default function SearchResults({
  results,
  hasQuery,
  isSearchingGmail,
  isGmailUnavailable,
  isGmailIncomplete,
  showBestFirst,
  importanceMap,
  onThreadPress,
}: SearchResultsProps) {
  const renderItem = useCallback(
    ({ item }: { item: SearchResult }) => (
      <EmailComponent
        id={item.thread.id}
        item={threadToEmailProps(item.thread, importanceMap)}
        onPress={onThreadPress}
      />
    ),
    [importanceMap, onThreadPress],
  );

  if (!hasQuery) {
    return (
      <View className="items-center py-8">
        <Text className="text-sm text-gray-600">Type to search</Text>
      </View>
    );
  }

  const status = isSearchingGmail
    ? 'Searching all mail…'
    : isGmailUnavailable
      ? 'Gmail is unavailable. Showing saved mail only.'
      : isGmailIncomplete
        ? 'Some results could not be loaded.'
        : null;

  if (results.length === 0) {
    return (
      <View className="items-center py-8">
        {isSearchingGmail ? (
          <ActivityIndicator color="white" />
        ) : (
          <Text className="text-sm text-gray-300">No results</Text>
        )}
        {status && <Text className="mt-2 text-xs text-gray-400">{status}</Text>}
      </View>
    );
  }

  return (
    <View className="flex-1">
      <FlashList
        data={results}
        keyExtractor={(item: SearchResult) => item.thread.id}
        renderItem={renderItem}
        keyboardShouldPersistTaps="handled"
        maintainVisibleContentPosition={{ disabled: true }}
        ListHeaderComponent={
          <View className="mb-2 flex-row items-center gap-2">
            <Text className="shrink text-xs text-gray-400">
              {results.length} {results.length === 1 ? 'result' : 'results'}
              {status ? ` • ${status}` : ''}
            </Text>
            {isSearchingGmail && (
              <ActivityIndicator size="small" color="#818cf8" />
            )}
            {showBestFirst && (
              <Pressable
                className="ml-auto"
                accessibilityRole="button"
                hitSlop={12}
                onPress={showBestFirst}
              >
                <Text className="text-xs font-medium text-indigo-400">
                  Best matches first
                </Text>
              </Pressable>
            )}
          </View>
        }
      />
    </View>
  );
}
