/**
 * Structured logging with pluggable sinks.
 *
 * The in-memory sink backs the in-app diagnostics view; a file sink arrives with
 * the diagnostics milestone. Logs never leave the device.
 */

export type LogLevel = 'debug' | 'info' | 'warn' | 'error';

const LEVEL_WEIGHT: Record<LogLevel, number> = {
  debug: 10,
  info: 20,
  warn: 30,
  error: 40,
};

export interface LogEntry {
  readonly timestamp: number;
  readonly level: LogLevel;
  readonly scope: string;
  readonly message: string;
  readonly details?: unknown;
}

export interface LogSink {
  write(entry: LogEntry): void;
}

export interface Logger {
  debug(message: string, details?: unknown): void;
  info(message: string, details?: unknown): void;
  warn(message: string, details?: unknown): void;
  error(message: string, details?: unknown): void;
  child(scope: string): Logger;
}

export class ConsoleSink implements LogSink {
  write(entry: LogEntry): void {
    const prefix = `[sono:${entry.scope}]`;
    const args: unknown[] = entry.details === undefined ? [prefix, entry.message] : [prefix, entry.message, entry.details];
    switch (entry.level) {
      case 'debug':
        console.debug(...args);
        break;
      case 'info':
        console.info(...args);
        break;
      case 'warn':
        console.warn(...args);
        break;
      case 'error':
        console.error(...args);
        break;
    }
  }
}

/** Fixed-capacity ring buffer used by the diagnostics screen. */
export class MemorySink implements LogSink {
  readonly capacity: number;
  private readonly buffer: LogEntry[] = [];

  constructor(capacity = 200) {
    if (!Number.isInteger(capacity) || capacity <= 0) {
      throw new RangeError('MemorySink capacity must be a positive integer');
    }
    this.capacity = capacity;
  }

  write(entry: LogEntry): void {
    this.buffer.push(entry);
    if (this.buffer.length > this.capacity) {
      this.buffer.shift();
    }
  }

  entries(): readonly LogEntry[] {
    return [...this.buffer];
  }

  clear(): void {
    this.buffer.length = 0;
  }
}

export function createLogger(scope: string, sinks: readonly LogSink[] = [], minimumLevel: LogLevel = 'info'): Logger {
  const threshold = LEVEL_WEIGHT[minimumLevel];

  const emit = (level: LogLevel, message: string, details?: unknown): void => {
    if (LEVEL_WEIGHT[level] < threshold) {
      return;
    }

    const entry: LogEntry = { timestamp: Date.now(), level, scope, message };
    if (details !== undefined) {
      Object.assign(entry, { details });
    }

    for (const sink of sinks) {
      try {
        sink.write(entry);
      } catch (sinkError) {
        // A broken sink must never break the caller.
        console.error('[sono:logger] sink failed', sinkError);
      }
    }
  };

  return {
    debug: (message, details) => emit('debug', message, details),
    info: (message, details) => emit('info', message, details),
    warn: (message, details) => emit('warn', message, details),
    error: (message, details) => emit('error', message, details),
    child: (childScope) => createLogger(`${scope}:${childScope}`, sinks, minimumLevel),
  };
}
