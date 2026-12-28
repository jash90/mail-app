import { chatCompletion } from '@/src/features/ai/services/cloud-api';
import { DEFAULT_CLOUD_MODEL_ID } from '@/src/features/ai/services/cloudModels';
import { useAiSettingsStore } from '@/src/shared/store/aiSettingsStore';
import * as SecureStore from 'expo-secure-store';

const messages = [{ role: 'user' as const, content: 'Hello' }];
const fetchMock = jest.fn();

beforeEach(() => {
  fetchMock.mockReset();
  global.fetch = fetchMock;
});

describe('chatCompletion', () => {
  it('names the host it could not reach', async () => {
    fetchMock.mockRejectedValue(new Error('fetch failed: bad URL'));

    await expect(chatCompletion(messages)).rejects.toThrow(
      'Could not reach api.z.ai',
    );
  });

  it('does not report a cancelled request as a connection problem', async () => {
    const controller = new AbortController();
    fetchMock.mockImplementation(async () => {
      controller.abort();
      throw new Error('Aborted');
    });

    await expect(chatCompletion(messages, controller.signal)).rejects.toThrow(
      'Aborted',
    );
  });

  it('tells refused input from a busy service', async () => {
    const respond = (status: number) => ({
      ok: false,
      status,
      json: async () => ({ error: { message: 'No' } }),
    });

    fetchMock.mockResolvedValueOnce(respond(400));
    await expect(chatCompletion(messages)).rejects.toMatchObject({
      code: 'REJECTED',
    });
    fetchMock.mockResolvedValueOnce(respond(429));
    await expect(chatCompletion(messages)).rejects.toMatchObject({
      code: 'API_ERROR',
    });
  });

  describe('model', () => {
    const answer = {
      ok: true,
      json: async () => ({ choices: [{ message: { content: 'Hi' } }] }),
    };
    const getSentModel = () =>
      JSON.parse(fetchMock.mock.calls[0][1].body).model as string;

    beforeEach(() => {
      fetchMock.mockResolvedValue(answer);
      useAiSettingsStore.setState({ cloudModelId: null });
    });

    it('sends the default until the user chooses one', async () => {
      await chatCompletion(messages);
      expect(getSentModel()).toBe(DEFAULT_CLOUD_MODEL_ID);
    });

    it('sends the model the user chose', async () => {
      useAiSettingsStore.getState().setCloudModelId('glm-5.4');
      await chatCompletion(messages);
      expect(getSentModel()).toBe('glm-5.4');
    });

    it('waits for the saved choice right after the app starts', async () => {
      jest
        .mocked(SecureStore.getItemAsync)
        .mockResolvedValueOnce(
          JSON.stringify({ state: { cloudModelId: 'glm-5.3' }, version: 0 }),
        );
      const hydrated = jest
        .spyOn(useAiSettingsStore.persist, 'hasHydrated')
        .mockReturnValue(false);

      await chatCompletion(messages);
      hydrated.mockRestore();
      expect(getSentModel()).toBe('glm-5.3');
    });

    it('still answers when the saved choice cannot be read', async () => {
      jest
        .mocked(SecureStore.getItemAsync)
        .mockRejectedValueOnce(new Error('Locked'));
      const hydrated = jest
        .spyOn(useAiSettingsStore.persist, 'hasHydrated')
        .mockReturnValue(false);

      await expect(chatCompletion(messages)).resolves.toBe('Hi');
      hydrated.mockRestore();
    });
  });
});
