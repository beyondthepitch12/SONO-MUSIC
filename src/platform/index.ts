/**
 * Platform boundary.
 *
 * This is the only place in the frontend that talks to Tauri. Feature code
 * imports from here, so the browser build and a future Android shell can swap
 * the implementation without touching UI or domain modules.
 */

export {
  isDesktopRuntime,
  parseRuntimeInfo,
  readDesktopRuntimeInfo,
  requireDesktop,
  type DesktopPlatform,
  type DesktopRuntimeInfo,
} from './runtime';
export { desktopLibrary, IMPORT_PROGRESS_EVENT } from './library';
export { desktopPlayback, PLAYBACK_STATE_EVENT } from './playback';
export { pickAudioFiles, pickMusicFolder, type PickedFiles } from './dialog';
