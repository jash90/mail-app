import { runWhenIdle } from '@/src/shared/services/runWhenIdle';

describe('runWhenIdle', () => {
  const originalRequest = globalThis.requestIdleCallback;
  const originalCancel = globalThis.cancelIdleCallback;
  const requestIdle = jest.fn();
  const cancelIdle = jest.fn();

  beforeEach(() => {
    requestIdle.mockReset().mockReturnValue(42);
    cancelIdle.mockReset();
    globalThis.requestIdleCallback = requestIdle;
    globalThis.cancelIdleCallback = cancelIdle;
  });

  afterAll(() => {
    globalThis.requestIdleCallback = originalRequest;
    globalThis.cancelIdleCallback = originalCancel;
  });

  it('defers the task until the runtime is idle', () => {
    const task = jest.fn();

    runWhenIdle(task);
    expect(task).not.toHaveBeenCalled();

    requestIdle.mock.calls[0][0]();
    expect(task).toHaveBeenCalledTimes(1);
  });

  it('sets a timeout so a busy runtime cannot starve the task', () => {
    runWhenIdle(jest.fn());

    expect(requestIdle.mock.calls[0][1].timeout).toBeGreaterThan(0);
  });

  it('cancels the scheduled task by its handle', () => {
    const handle = runWhenIdle(jest.fn());
    expect(cancelIdle).not.toHaveBeenCalled();

    handle.cancel();
    expect(cancelIdle).toHaveBeenCalledWith(42);
  });
});
