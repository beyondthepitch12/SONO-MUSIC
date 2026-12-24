# Windows playback checklist

Automated tests prove that the queue, the state machine, and the decoder behave correctly. They
cannot prove that a Windows machine produces sound. This checklist is the manual verification that
turns "the engine should work on Windows" into "the engine works on Windows".

Nothing in this file has been executed on Windows yet. The foundation and library milestones were
built on Linux, and the audio milestone was verified on Linux without a sound card (decoding and
seeking tested, output device not tested). Update the result table only with what you actually saw.

## 1. Prerequisites

| Requirement | Check |
| --- | --- |
| Windows 10 or 11, x64 | `winver` |
| WebView2 runtime (usually present on Windows 11) | `Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'` |
| Visual Studio Build Tools with the "Desktop development with C++" workload | `link.exe` available in a Developer Prompt |
| Rust MSVC toolchain | `rustup default stable-msvc`, then `rustc -V` |
| Node.js 24 | `node -v` |
| Repository dependencies | `npm ci` |

If any of these are missing, `npm run desktop:build` fails before any SONO code runs. Record the
missing item rather than working around it.

## 2. Build

```powershell
npm run typecheck
npm run lint
npm test
npm run desktop:build
```

Expected: the installer and executable appear under `src-tauri/target/release/bundle/`. Record the
exact path and file size. A successful `cargo build` alone is not a packaged build.

## 3. Playback checks

Use a folder that contains at least one MP3, one FLAC, and one WAV file. Copy a small file into the
folder twice to create a two-track queue.

| # | Step | Expected |
| --- | --- | --- |
| 1 | Add the folder and let the import finish | Tracks appear; durations match the files |
| 2 | Click a track | Audio starts; the title, artwork, and duration appear in the player bar and panel |
| 3 | Watch the timeline for 10 seconds | It advances smoothly and matches the audio; no jumps or freezes |
| 4 | Press Pause, then Play | Audio stops and resumes at the same position |
| 5 | Drag the seek bar to the middle, release | Audio continues from the new position; the label matches |
| 6 | Click Next, then Previous within 3 seconds | Next plays the next track; Previous returns to the previous one |
| 7 | Let a track play past 3 seconds, then press Previous | The same track restarts from 0:00 |
| 8 | Drag the volume slider, then press Mute | Level changes; mute silences; unmute restores the previous level |
| 9 | Hover a track row and press "Add to queue" | The entry appears in the panel queue without interrupting playback |
| 10 | Click a queue entry | That entry starts playing and is highlighted |
| 11 | Remove the playing entry from the queue | Playback stops, the player shows nothing playing, no other track starts |
| 12 | Press Clear | The queue empties; playback stops |
| 13 | Let the last track reach its end | Status becomes ended at the track's full duration; nothing auto-plays |
| 14 | Delete a file on disk, then rescan | The row shows "Missing file" and Play is unavailable for it |
| 15 | Add an Opus file and try to play it | The player reports that OPUS cannot be decoded; nothing pretends to play |
| 16 | Unplug headphones during playback | Playback stops with a device error; press Play to reopen the output |
| 17 | Lock the screen, wait, unlock | No crash; playback state is consistent |
| 18 | Close the window | The process exits and releases the audio device (no SONO entry in the Windows volume mixer) |
| 19 | Start SONO again | It opens cleanly; the queue is empty because it is not persisted yet |

## 4. What to record

| Date | Windows version | Build result | Checks passed | Failures | Tester |
| --- | --- | --- | --- | --- | --- |
| — | — | Not run | — | — | — |

Report a failure with: the step number, what happened, whether it is reproducible, the file format
involved, and any message shown in the player bar or the console (`npm run desktop:dev`).
