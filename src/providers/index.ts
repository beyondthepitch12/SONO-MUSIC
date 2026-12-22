/**
 * Music provider adapter contract and registry.
 *
 * A provider is the only place that knows how to talk to a source of music —
 * local files, or an online service used through its authorised API. Providers
 * are replaceable: the rest of SONO depends on this interface, never on a
 * specific service.
 *
 * Only the registry is implemented in this milestone. No provider adapters exist
 * yet, so the registry starts empty on purpose.
 */

import type { ProviderId } from '@/core/ids';

export interface ProviderCapabilities {
  /** Can enumerate files the user already owns on this device. */
  readonly localLibrary: boolean;
  /** Can stream audio through an authorised API. */
  readonly streaming: boolean;
  /** Can download audio the user is entitled to. */
  readonly downloads: boolean;
  readonly search: boolean;
  readonly lyrics: boolean;
  /** Reports when the provider needs credentials before use. */
  readonly requiresCredentials: boolean;
}

export type ProviderKind = 'local' | 'remote';

export interface MusicProvider {
  readonly id: ProviderId;
  readonly displayName: string;
  readonly kind: ProviderKind;
  readonly capabilities: ProviderCapabilities;
}

export class DuplicateProviderError extends Error {
  readonly providerId: string;

  constructor(providerId: string) {
    super(`A music provider with id "${providerId}" is already registered.`);
    this.name = 'DuplicateProviderError';
    this.providerId = providerId;
  }
}

export class ProviderRegistry {
  private readonly providers = new Map<string, MusicProvider>();

  register(provider: MusicProvider): void {
    if (provider.id.trim() === '') {
      throw new Error('A music provider must have a non-empty id.');
    }
    if (this.providers.has(provider.id)) {
      throw new DuplicateProviderError(provider.id);
    }
    this.providers.set(provider.id, provider);
  }

  unregister(providerId: string): boolean {
    return this.providers.delete(providerId);
  }

  get(providerId: string): MusicProvider | undefined {
    return this.providers.get(providerId);
  }

  has(providerId: string): boolean {
    return this.providers.has(providerId);
  }

  list(): readonly MusicProvider[] {
    return [...this.providers.values()];
  }
}
