/**
 * Play behaviour shared by the track lists.
 *
 * Clicking the track that is already playing pauses it; clicking any other track
 * replaces the queue with the visible list and starts at that row. Both paths go
 * through the backend, so the button never guesses what happened.
 */

import { useCallback } from 'react';

import type { TrackId } from '@/core/ids';
import { playbackActions, usePlayback } from '@/playback/store';

export interface TrackPlayback {
  readonly currentTrackId: TrackId | null;
  readonly isPlaying: boolean;
  readonly play: (trackId: TrackId) => void;
}

export function useTrackPlay(playableIds: readonly TrackId[]): TrackPlayback {
  const { playback } = usePlayback();
  const currentTrackId = playback.track?.trackId ?? null;
  const isPlaying = playback.status === 'playing';

  const play = useCallback(
    (trackId: TrackId) => {
      if (currentTrackId === trackId && isPlaying) {
        void playbackActions.toggle();
        return;
      }
      const index = playableIds.indexOf(trackId);
      if (index < 0) {
        return;
      }
      void playbackActions.playTracks(playableIds, index);
    },
    [currentTrackId, isPlaying, playableIds],
  );

  return { currentTrackId, isPlaying, play };
}
