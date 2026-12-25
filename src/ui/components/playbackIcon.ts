import type { IconName } from '@/ui/components/Icon';

/**
 * The row button performs the action its icon shows, and the same action its
 * label announces: pause while the current track plays, play otherwise.
 */
export function playButtonIcon(isCurrent: boolean, isPlaying: boolean): IconName {
  return isCurrent && isPlaying ? 'pause' : 'play';
}
