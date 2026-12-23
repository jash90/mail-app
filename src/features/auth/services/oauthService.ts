import { GOOGLE_AUTH } from '@/src/shared/config/constants';
import { Sentry } from '@/src/shared/services/sentry';
import { isOnline } from '@/src/shared/services/connection';
import { AuthError } from '@/src/shared/services/errors';
import { GoogleUser } from '@/src/shared/store/authStore';
import { GoogleSignin } from '@react-native-google-signin/google-signin';
import * as SecureStore from 'expo-secure-store';

const TOKEN_KEY_PREFIX = 'oauth_tokens_';
export const TOKEN_EXPIRY_BUFFER_MS = 60_000;
export const TOKEN_LIFETIME_MS = 3_600_000;

let googleSignInConfigured = false;

/**
 * Ensure GoogleSignin is configured. Safe to call multiple times.
 * Must be called before any GoogleSignin API usage (getTokens, signInSilently, etc.).
 */
export function ensureGoogleSignInConfigured(): void {
  if (googleSignInConfigured) return;
  GoogleSignin.configure({
    iosClientId: GOOGLE_AUTH.iosClientId,
    scopes: GOOGLE_AUTH.scopes,
  });
  googleSignInConfigured = true;
}

/** Reset GoogleSignin config flag. Call on logout so re-login reconfigures. */
export function resetGoogleSignInConfig(): void {
  googleSignInConfigured = false;
}

export interface StoredTokens {
  access_token: string;
  refresh_token: string;
  expiry_time: number; // epoch ms
  user: GoogleUser | null;
}

export async function getStoredTokens(
  accountType: string,
): Promise<StoredTokens | null> {
  const raw = await SecureStore.getItemAsync(
    `${TOKEN_KEY_PREFIX}${accountType}`,
  );
  if (!raw) return null;

  try {
    return JSON.parse(raw) as StoredTokens;
  } catch {
    return null;
  }
}

export function isTokenExpired(tokens: StoredTokens): boolean {
  return Date.now() >= tokens.expiry_time - TOKEN_EXPIRY_BUFFER_MS;
}

export async function storeTokens(
  accountType: string,
  tokens: StoredTokens,
): Promise<void> {
  await SecureStore.setItemAsync(
    `${TOKEN_KEY_PREFIX}${accountType}`,
    JSON.stringify(tokens),
  );
}

export async function resetTokens(): Promise<void> {
  await SecureStore.deleteItemAsync(`${TOKEN_KEY_PREFIX}gmail`);
}

type RefreshedTokens = { access_token: string; expiry_time: number };

let refreshing: Promise<RefreshedTokens | null> | null = null;

/**
 * Get a new access token without asking the user. Returns null when they have to
 * sign in again, and throws when there is no connection, so being offline never
 * signs anyone out. Calls made at the same time share one refresh, because on
 * Android a second one would cancel the first.
 */
export function refreshGmailTokens(): Promise<RefreshedTokens | null> {
  refreshing ??= refreshOrExplain().finally(() => {
    refreshing = null;
  });
  return refreshing;
}

async function refreshOrExplain(): Promise<RefreshedTokens | null> {
  try {
    return await refreshSilently();
  } catch (e) {
    if (!(await isOnline())) {
      throw new AuthError('REFRESH_FAILED', 'No connection', e);
    }
  }

  // The connection may have come back after the first attempt
  try {
    return await refreshSilently();
  } catch (e) {
    const authErr = new AuthError('REFRESH_FAILED', 'Token refresh failed', e);
    Sentry.captureException(authErr);
    console.error('[refreshGmailTokens]', authErr.message);
    return null;
  }
}

async function refreshSilently(): Promise<RefreshedTokens | null> {
  // Ensure GoogleSignin is configured before any API call
  ensureGoogleSignInConfigured();

  // Restore the session if needed
  if (!GoogleSignin.getCurrentUser()) await GoogleSignin.signInSilently();

  const { accessToken } = await GoogleSignin.getTokens();
  if (!accessToken) return null;

  const existing = await getStoredTokens('gmail');
  const expiryTime = Date.now() + TOKEN_LIFETIME_MS;

  await storeTokens('gmail', {
    access_token: accessToken,
    refresh_token: '',
    expiry_time: expiryTime,
    user: existing?.user ?? null,
  });

  return { access_token: accessToken, expiry_time: expiryTime };
}

/** Perform interactive Google Sign-In. Returns user payload + access token.
 *  Wraps GoogleSignin so screens never import the SDK directly.
 */
export async function signInWithGoogle(): Promise<{
  user: GoogleUser;
  accessToken: string;
  idToken: string | null;
}> {
  ensureGoogleSignInConfigured();
  await GoogleSignin.hasPlayServices();
  const userInfo = await GoogleSignin.signIn();
  const data = userInfo.data;
  if (!data?.user)
    throw new AuthError('SIGN_IN_CANCELLED', 'User cancelled sign-in');

  const { accessToken } = await GoogleSignin.getTokens();
  return {
    user: {
      id: data.user.id,
      email: data.user.email,
      name: data.user.name ?? '',
      givenName: data.user.givenName ?? '',
      familyName: data.user.familyName ?? '',
      photo: data.user.photo ?? null,
      idToken: data.idToken ?? null,
    },
    accessToken,
    idToken: data.idToken ?? null,
  };
}

export async function initializeTokens(): Promise<void> {
  // Always configure GoogleSignin on init so token refresh works
  ensureGoogleSignInConfigured();

  const tokens = await getStoredTokens('gmail');
  if (!tokens) return;
  if (isTokenExpired(tokens)) {
    try {
      await refreshGmailTokens();
    } catch {
      // Offline. Saved mail still opens, and the next request refreshes again
    }
  }
}
