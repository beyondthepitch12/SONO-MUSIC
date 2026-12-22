/**
 * Application-wide logger and in-memory log buffer.
 *
 * The buffer feeds the Diagnostics screen. Logs are local-only; nothing is
 * transmitted anywhere.
 */

import { ConsoleSink, MemorySink, createLogger, type Logger } from '@/diagnostics/logger';

export const diagnosticsBuffer = new MemorySink(200);

export const appLogger: Logger = createLogger('app', [new ConsoleSink(), diagnosticsBuffer]);

export type { LogEntry, LogLevel } from '@/diagnostics/logger';
