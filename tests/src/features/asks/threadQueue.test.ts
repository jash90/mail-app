import {
  getNextInQueue,
  toQueue,
} from '@/src/features/asks/services/threadQueue';

describe('getNextInQueue', () => {
  const queue = toQueue(['acc_1', 'acc_2']);

  it('goes on to the end of the queue', () => {
    expect(getNextInQueue(queue, 'acc_1')).toBe('acc_2');
    expect(getNextInQueue(queue, 'acc_2')).toBeUndefined();
  });

  it('has nothing next outside a queue', () => {
    expect(getNextInQueue(undefined, 'acc_1')).toBeUndefined();
    expect(getNextInQueue(queue, 'acc_9')).toBeUndefined();
  });
});
