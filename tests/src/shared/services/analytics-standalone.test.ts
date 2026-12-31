jest.mock('@/src/shared/services/posthog', () => ({ posthog: undefined }));
jest.mock('@/src/shared/services/kateTelemetry', () => ({
  mirrorEvent: jest.fn(),
}));
import { mirrorEvent } from '@/src/shared/services/kateTelemetry';
import { analytics } from '@/src/shared/services/analytics';

it('reports explicit events without sending identification data when PostHog is absent', () => {
  analytics.login('user-1', 'private@example.com');
  analytics.screenViewed('InboxScreen');
  expect(mirrorEvent).toHaveBeenCalledTimes(2);
  expect(mirrorEvent).toHaveBeenCalledWith({ event: 'user_logged_in' });
  expect(mirrorEvent).toHaveBeenCalledWith({
    event: '$screen',
    properties: { screen: 'InboxScreen' },
  });
});
