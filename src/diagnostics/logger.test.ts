import { describe, expect, it } from 'vitest';

import { MemorySink, createLogger } from '@/diagnostics/logger';

describe('logger', () => {
  it('writes entries to every sink', () => {
    const first = new MemorySink();
    const second = new MemorySink();
    const logger = createLogger('test', [first, second]);

    logger.info('hello');

    expect(first.entries()).toHaveLength(1);
    expect(second.entries()).toHaveLength(1);
    expect(first.entries()[0]).toMatchObject({ level: 'info', scope: 'test', message: 'hello' });
  });

  it('filters entries below the minimum level', () => {
    const sink = new MemorySink();
    const logger = createLogger('test', [sink], 'warn');

    logger.debug('ignored');
    logger.info('ignored');
    logger.warn('kept');
    logger.error('kept');

    expect(sink.entries().map((entry) => entry.level)).toEqual(['warn', 'error']);
  });

  it('scopes child loggers', () => {
    const sink = new MemorySink();
    createLogger('app', [sink]).child('library').info('scan');

    expect(sink.entries()[0]?.scope).toBe('app:library');
  });

  it('keeps only the newest entries when the buffer is full', () => {
    const sink = new MemorySink(2);
    const logger = createLogger('test', [sink]);

    logger.info('one');
    logger.info('two');
    logger.info('three');

    expect(sink.entries().map((entry) => entry.message)).toEqual(['two', 'three']);
  });

  it('survives a failing sink', () => {
    const working = new MemorySink();
    const broken = {
      write() {
        throw new Error('disk full');
      },
    };
    const logger = createLogger('test', [broken, working]);

    expect(() => logger.error('still logged')).not.toThrow();
    expect(working.entries()).toHaveLength(1);
  });
});
