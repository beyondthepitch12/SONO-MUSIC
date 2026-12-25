import { describe, expect, it } from 'vitest';

import { createCoalescingSender } from '@/playback/coalescingSender';

/** A send function that never settles until the test releases it. */
function deferredSender() {
  const calls: number[] = [];
  const release: (() => void)[] = [];

  const send = (value: number): Promise<void> => {
    calls.push(value);
    return new Promise<void>((resolve) => {
      release.push(resolve);
    });
  };

  return {
    send,
    calls,
    /** Completes the oldest outstanding command. */
    async releaseOne(): Promise<void> {
      const next = release.shift();
      next?.();
      // Let the promise callbacks run.
      await Promise.resolve();
      await Promise.resolve();
    },
    outstanding: () => release.length,
  };
}

describe('createCoalescingSender', () => {
  it('sends the first value immediately', () => {
    const { send, calls } = deferredSender();
    const sender = createCoalescingSender(send, { intervalMs: 60, now: () => 0 });

    sender.push(0.4);
    expect(calls).toEqual([0.4]);
  });

  it('replaces the wanted value instead of queueing commands while one is in flight', async () => {
    const { send, calls, releaseOne } = deferredSender();
    let clock = 0;
    const sender = createCoalescingSender(send, { intervalMs: 60, now: () => clock });

    sender.push(0.1);
    // A drag: many values arrive while the first command is still on the wire.
    for (const value of [0.2, 0.3, 0.35, 0.42]) {
      clock += 16;
      sender.push(value);
    }
    expect(calls).toEqual([0.1]);

    clock += 100;
    await releaseOne();

    // Only the newest value was worth sending; the intermediate ones were dropped.
    expect(calls).toEqual([0.1, 0.42]);
  });

  it('never has more than one command in flight', async () => {
    const { send, calls, outstanding, releaseOne } = deferredSender();
    let clock = 0;
    const sender = createCoalescingSender(send, { intervalMs: 0, now: () => clock });

    sender.push(0.1);
    clock += 10;
    sender.push(0.2);
    clock += 10;
    sender.push(0.3);

    expect(outstanding()).toBe(1);
    expect(calls).toEqual([0.1]);

    await releaseOne();
    expect(calls).toEqual([0.1, 0.3]);
    expect(outstanding()).toBe(1);
  });

  it('does not send a value the backend already holds', () => {
    const { send, calls } = deferredSender();
    const sender = createCoalescingSender(send, { intervalMs: 0, now: () => 0 });

    sender.push(0.5);
    sender.push(0.5);

    expect(calls).toEqual([0.5]);
  });

  it('respects the rate limit between commands', async () => {
    const { send, calls, releaseOne } = deferredSender();
    let clock = 0;
    const sender = createCoalescingSender(send, { intervalMs: 60, now: () => clock });

    sender.push(0.1);
    await releaseOne();

    clock += 10;
    sender.push(0.2);
    expect(calls, 'too soon after the last command').toEqual([0.1]);

    clock += 60;
    sender.push(0.3);
    expect(calls).toEqual([0.1, 0.3]);
  });

  it('flush sends the newest value immediately, even inside the rate limit', async () => {
    const { send, calls, releaseOne } = deferredSender();
    let clock = 0;
    const sender = createCoalescingSender(send, { intervalMs: 60, now: () => clock });

    sender.push(0.1);
    await releaseOne();

    clock += 5;
    sender.push(0.2);
    const flushed = sender.flush();

    expect(calls).toEqual([0.1, 0.2]);
    await releaseOne();
    await flushed;
    expect(sender.settled()).toBe(true);
  });

  it('flush resolves only once the backend has the last value', async () => {
    const { send, calls, releaseOne } = deferredSender();
    const clock = 0;
    const sender = createCoalescingSender(send, { intervalMs: 0, now: () => clock });

    sender.push(0.1);
    let resolved = false;
    const flushed = sender.flush().then(() => {
      resolved = true;
    });

    expect(resolved).toBe(false);
    expect(calls).toEqual([0.1]);

    await releaseOne();
    await flushed;
    expect(resolved).toBe(true);
  });

  it('a stale reply cannot clear a newer wanted value', async () => {
    const { send, calls, releaseOne } = deferredSender();
    let clock = 0;
    const sender = createCoalescingSender(send, { intervalMs: 0, now: () => clock });

    sender.push(0.1);
    clock += 5;
    sender.push(0.9);

    // The reply for 0.1 lands: it must not satisfy the request for 0.9.
    await releaseOne();
    expect(sender.settled()).toBe(false);
    expect(calls).toEqual([0.1, 0.9]);

    await releaseOne();
    expect(sender.settled()).toBe(true);
  });

  it('recovers after a refused command instead of wedging', async () => {
    const calls: number[] = [];
    const send = (value: number): Promise<void> => {
      calls.push(value);
      return value === 0.2 ? Promise.reject(new Error('refused')) : Promise.resolve();
    };
    let clock = 0;
    const sender = createCoalescingSender(send, { intervalMs: 0, now: () => clock });

    sender.push(0.2);
    await Promise.resolve();
    await Promise.resolve();
    expect(sender.settled(), 'a refusal is not retried in a loop').toBe(true);

    clock += 5;
    sender.push(0.6);
    await Promise.resolve();
    expect(calls).toEqual([0.2, 0.6]);
  });
});
