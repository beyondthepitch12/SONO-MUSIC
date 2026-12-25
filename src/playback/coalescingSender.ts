/**
 * Coalesced delivery of a value that changes faster than the backend should hear
 * about it.
 *
 * Dragging a slider produces a value per pointer move, and at 60 Hz an uncoalesced
 * drag would send sixty commands a second and repaint from sixty replies. This
 * keeps at most one command in flight, always sends the newest value, and never
 * lets an older value win:
 *
 * - `push` records the wanted value and sends it now if nothing is in flight and
 *   the rate limit allows; otherwise the send happens when the flight ends, with
 *   whatever value is newest at that point.
 * - While a command runs, newer pushes only replace the wanted value, so the number
 *   of commands is bounded by the backend's latency rather than by the mouse.
 * - `flush` sends the last value immediately and resolves once everything is acked,
 *   which is what a pointer release needs.
 *
 * The clock is injectable so tests can drive time instead of sleeping.
 */
export interface SenderOptions {
  /** Minimum gap between two commands, in milliseconds. */
  readonly intervalMs?: number;
  readonly now?: () => number;
}

export interface CoalescingSender {
  /** Records the value the user wants and sends it as soon as allowed. */
  push(value: number): void;
  /** Sends the newest value now and resolves when everything is acked. */
  flush(): Promise<void>;
  /** True when the backend has the newest value. */
  settled(): boolean;
}

const DEFAULT_INTERVAL_MS = 60;

export function createCoalescingSender(
  send: (value: number) => Promise<void>,
  options: SenderOptions = {},
): CoalescingSender {
  const intervalMs = options.intervalMs ?? DEFAULT_INTERVAL_MS;
  const now = options.now ?? (() => Date.now());

  let wanted: number | null = null;
  /** What the backend holds, or the last value it refused. */
  let acked: number | null = null;
  let inFlight: number | null = null;
  let lastSentAt = Number.NEGATIVE_INFINITY;
  let timer: ReturnType<typeof setTimeout> | null = null;
  let waiting: (() => void)[] = [];

  const settledNow = (): boolean => inFlight === null && (wanted === null || wanted === acked);

  function resolveWaiters(): void {
    if (!settledNow()) {
      return;
    }
    const pending = waiting;
    waiting = [];
    for (const resolve of pending) {
      resolve();
    }
  }

  function start(next: number): void {
    inFlight = next;
    lastSentAt = now();
    void send(next).then(
      () => {
        acked = next;
        inFlight = null;
        // A newer value arrived while this one was on the wire: send it now.
        maybeSend();
        resolveWaiters();
      },
      () => {
        // A refused command must not be retried in a loop: the reply already told
        // the store what the backend really holds. The next push starts again.
        acked = next;
        inFlight = null;
        resolveWaiters();
      },
    );
  }

  function maybeSend(force = false): void {
    if (inFlight !== null || wanted === null || wanted === acked) {
      return;
    }
    if (!force) {
      const wait = intervalMs - (now() - lastSentAt);
      if (wait > 0) {
        timer ??= setTimeout(() => {
          timer = null;
          maybeSend();
        }, wait);
        return;
      }
    }
    if (timer !== null) {
      clearTimeout(timer);
      timer = null;
    }
    start(wanted);
  }

  return {
    push(value: number): void {
      wanted = value;
      maybeSend();
    },
    flush(): Promise<void> {
      return new Promise<void>((resolve) => {
        waiting.push(resolve);
        maybeSend(true);
        resolveWaiters();
      });
    },
    settled: settledNow,
  };
}
