import { describe, expect, it } from 'vitest';

import { asProviderId } from '@/core/ids';
import { DuplicateProviderError, ProviderRegistry, type MusicProvider } from '@/providers';

const provider = (id: string, displayName = id): MusicProvider => ({
  id: asProviderId(id),
  displayName,
  kind: 'local',
  capabilities: {
    localLibrary: true,
    streaming: false,
    downloads: false,
    search: true,
    lyrics: false,
    requiresCredentials: false,
  },
});

describe('ProviderRegistry', () => {
  it('starts empty', () => {
    expect(new ProviderRegistry().list()).toEqual([]);
  });

  it('registers and lists providers in insertion order', () => {
    const registry = new ProviderRegistry();
    registry.register(provider('local', 'This device'));
    registry.register(provider('remote', 'Example service'));

    expect(registry.list().map((item) => item.id)).toEqual(['local', 'remote']);
    expect(registry.has('local')).toBe(true);
    expect(registry.get('remote')?.displayName).toBe('Example service');
  });

  it('rejects duplicate ids', () => {
    const registry = new ProviderRegistry();
    registry.register(provider('local'));

    expect(() => registry.register(provider('local'))).toThrow(DuplicateProviderError);
  });

  it('rejects blank ids', () => {
    const registry = new ProviderRegistry();

    expect(() => registry.register(provider('  '))).toThrow(/non-empty id/);
  });

  it('unregisters providers', () => {
    const registry = new ProviderRegistry();
    registry.register(provider('local'));

    expect(registry.unregister('local')).toBe(true);
    expect(registry.unregister('local')).toBe(false);
    expect(registry.list()).toEqual([]);
  });
});
