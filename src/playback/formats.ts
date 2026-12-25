/**
 * Which library files the audio engine can decode.
 *
 * The importer accepts more formats than the decoder handles today (Opus, APE,
 * WavPack, Musepack and raw ADTS AAC are imported but not playable). The backend
 * is the authority: this module only helps the UI avoid offering a Play control
 * for a file that would immediately fail.
 */

/** Lower-case extension of a path, or null when it has none. */
export function fileExtension(path: string): string | null {
  const name = path.split(/[\\/]/).pop() ?? '';
  const dot = name.lastIndexOf('.');
  if (dot <= 0 || dot === name.length - 1) {
    return null;
  }
  return name.slice(dot + 1).toLowerCase();
}

export function isPlayableFile(path: string, formats: readonly string[]): boolean {
  const extension = fileExtension(path);
  if (extension === null) {
    return false;
  }
  return formats.some((format) => format.toLowerCase() === extension);
}
