import { StyledSafeAreaView } from '@/src/shared/components/StyledSafeAreaView';
import {
  CloudModelPicker,
  LocalModelManager,
  TOKEN_TRACKING_ENABLED,
} from '@/src/features/ai';
import { clearTokenCache } from '@/src/features/gmail';
import {
  deleteSpeechAudio,
  deleteSpeechData,
  VoicePicker,
} from '@/src/features/tts';
import { analytics } from '@/src/shared/services/analytics';
import { clearLocalData } from '@/src/shared/db/repositories/localData';
import { queryClient } from '@/src/shared/services/queryClient';
import { Sentry } from '@/src/shared/services/sentry';
import {
  resetTokens,
  resetGoogleSignInConfig,
} from '@/src/features/auth/services/oauthService';
import { useAuthStore } from '@/src/shared/store/authStore';
import Icon from '@expo/vector-icons/SimpleLineIcons';
import { useRouter } from 'expo-router';
import {
  Alert,
  View,
  Text,
  TextInput,
  Pressable,
  ScrollView,
} from 'react-native';

export default function SettingsScreen() {
  const router = useRouter();

  const user = useAuthStore((s) => s.user);
  const clearUser = useAuthStore((s) => s.clearUser);

  const handleLogout = () => {
    Sentry.setUser(null);
    analytics.logout();
    clearLocalData();
    // The audio says what is in the mail of this account
    deleteSpeechAudio().catch(() => {});
    queryClient.clear();
    clearUser();
    clearTokenCache();
    resetTokens();
    resetGoogleSignInConfig();
    router.replace('/');
  };

  const handleDeleteAll = () => {
    Alert.alert(
      'Usuń wszystkie dane',
      'Wszystkie lokalne dane (e-maile, podsumowania, modele TTS) zostaną usunięte i nastąpi wylogowanie. Czy kontynuować?',
      [
        { text: 'Anuluj', style: 'cancel' },
        {
          text: 'Usuń i wyloguj',
          style: 'destructive',
          onPress: async () => {
            await deleteSpeechData();
            handleLogout();
          },
        },
      ],
    );
  };

  return (
    <StyledSafeAreaView className="flex-1 bg-black" edges={['top']}>
      <ScrollView className="flex-1 p-4">
        <Text className="pb-4 text-left text-3xl font-bold text-white">
          Settings
        </Text>

        <Text className="text-base font-semibold text-white">
          Account Email
        </Text>
        <TextInput
          className="mb-6 h-[50px] rounded-lg bg-zinc-900 p-3 text-[16px] text-white"
          value={user?.email ?? ''}
          editable={false}
        />

        <LocalModelManager />

        <View className="mt-6 gap-1">
          <CloudModelPicker />
          <VoicePicker />

          <Pressable
            className="flex-row items-center justify-between rounded-xl bg-zinc-900 px-4 py-3.5"
            onPress={() => router.push('/contact-tiers')}
          >
            <View className="flex-row items-center gap-3">
              <Icon name="people" size={18} color="#a1a1aa" />
              <Text className="text-base text-white">Contact Tiers</Text>
            </View>
            <Icon name="arrow-right" size={14} color="#52525b" />
          </Pressable>

          {TOKEN_TRACKING_ENABLED && (
            <Pressable
              className="flex-row items-center justify-between rounded-xl bg-zinc-900 px-4 py-3.5"
              onPress={() => router.push('/ai-tokens')}
            >
              <View className="flex-row items-center gap-3">
                <Icon name="energy" size={18} color="#a1a1aa" />
                <Text className="text-base text-white">AI Token Usage</Text>
              </View>
              <Icon name="arrow-right" size={14} color="#52525b" />
            </Pressable>
          )}
        </View>
      </ScrollView>

      <View className="gap-3 p-4">
        <Pressable className="rounded-2xl bg-white p-4" onPress={handleLogout}>
          <Text className="text-center text-lg font-semibold text-black">
            Logout
          </Text>
        </Pressable>
        <Pressable
          className="rounded-2xl bg-red-600 p-4"
          onPress={handleDeleteAll}
        >
          <Text className="text-center text-lg font-semibold text-white">
            Usuń dane i wyloguj
          </Text>
        </Pressable>
      </View>
    </StyledSafeAreaView>
  );
}
