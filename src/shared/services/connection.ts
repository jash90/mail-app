const TIMEOUT_MS = 5_000;

/** Whether Google can be reached. Any answer counts, whatever its status. */
export async function isOnline(): Promise<boolean> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), TIMEOUT_MS);
  try {
    await fetch('https://www.googleapis.com/generate_204', {
      method: 'HEAD',
      signal: controller.signal,
    });
    return true;
  } catch {
    return false;
  } finally {
    clearTimeout(timer);
  }
}
