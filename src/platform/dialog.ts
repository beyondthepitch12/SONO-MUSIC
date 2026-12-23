import { open } from '@tauri-apps/plugin-dialog';

import { SonoError } from '@/core/errors';
import { err, ok, type Result } from '@/core/result';

import { requireDesktop } from './runtime';

/**
 * Native file and folder pickers.
 *
 * The dialog plugin returns only what the user selected. SONO never enumerates
 * the filesystem on its own, so nothing outside the selection is ever read.
 */

export interface PickedFiles {
  readonly paths: readonly string[];
}

export async function pickAudioFiles(
  extensions: readonly string[],
): Promise<Result<PickedFiles, SonoError>> {
  try {
    requireDesktop('choose music files');
  } catch (cause) {
    return err(cause instanceof SonoError ? cause : new SonoError('platform-unavailable', String(cause)));
  }

  try {
    const selection = await open({
      multiple: true,
      directory: false,
      title: 'Import music',
      filters: [{ name: 'Audio', extensions: [...extensions] }],
    });

    if (selection === null || selection === undefined) {
      return ok({ paths: [] });
    }

    const paths = Array.isArray(selection) ? selection : [selection];
    return ok({ paths: paths.filter((path): path is string => typeof path === 'string') });
  } catch (cause) {
    return err(new SonoError('unknown', 'The file picker could not be opened.', { cause }));
  }
}

export async function pickMusicFolder(): Promise<Result<string | null, SonoError>> {
  try {
    requireDesktop('choose a music folder');
  } catch (cause) {
    return err(cause instanceof SonoError ? cause : new SonoError('platform-unavailable', String(cause)));
  }

  try {
    const selection = await open({
      multiple: false,
      directory: true,
      title: 'Add a music folder',
    });

    return ok(typeof selection === 'string' ? selection : null);
  } catch (cause) {
    return err(new SonoError('unknown', 'The folder picker could not be opened.', { cause }));
  }
}
