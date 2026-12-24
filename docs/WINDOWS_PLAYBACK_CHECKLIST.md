# Windows playback checklist

**Status: not run.** Nothing in this file has been executed on Windows yet. Milestones 1–3 were built on
Linux; the audio engine was verified there without a sound card (decoding and seeking tested through a
generated WAV, output device not tested). Fill in the result table at the end only with what you
actually saw.

What this checklist is for: proving that a Windows machine produces sound from SONO, and that the
transport controls behave. Automated tests already cover the queue, the state machine, the decoder, and
every error path — they cannot cover WASAPI, a real speaker, or a real device change.

## 0. What you are testing

| Item | Value |
| --- | --- |
| Branch | `milestone-3-playback` |
| Code under test | `feb43e7659ccee2e637f032a516f2731d131adf1` (the playback implementation) |
| Later commits | Documentation only. This checklist was revised after the code commit, so the branch head is newer than the code commit |
| Pull request | <https://github.com/beyondthepitch12/SONO-MUSIC/pull/3> |
| Version | 0.1.0 |

Verify after checkout that the code you build is the code that was reviewed. The second command must
list files under `docs/` only; if it lists anything else, stop and report it.

```powershell
git rev-parse HEAD
# b45c30f… or newer

git diff --stat feb43e7659ccee2e637f032a516f2731d131adf1 HEAD
# expected: one or two files, both under docs/
```

If you would rather test the exact code commit with no documentation changes on top:

```powershell
git checkout feb43e7659ccee2e637f032a516f2731d131adf1
```

## 1. Prerequisites

| Requirement | Why SONO needs it | Check |
| --- | --- | --- |
| Windows 10 1809+ or Windows 11, x64 | Tauri 2 and WASAPI targets | `winver` |
| Visual Studio 2022 Build Tools, workload **Desktop development with C++** (MSVC v143 + Windows 10/11 SDK) | `rusqlite` compiles SQLite from C source with `cc`, the Windows API crates need the SDK import libraries, and Tauri needs `link.exe` | `cl.exe` and `link.exe` resolve in a *Developer PowerShell* |
| Rust, MSVC toolchain, 1.87 or newer | `rust-version = 1.87` because of rodio 0.23 | `rustc -V` and `rustup show` (host must contain `msvc`) |
| WebView2 runtime | Tauri renders the UI with it; preinstalled on Windows 11 and current Windows 10 | `Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'` (an error here means it is missing) |
| Node.js 24 and npm | Frontend build | `node -v`, `npm -v` |
| An enabled output device (speakers or headphones) | SONO has no silent fallback: with no device it reports `audio-device-unavailable` | Windows Settings → System → Sound |
| ~4 GB free disk, internet for the first build | Cargo registry, Tauri downloads NSIS and the WebView2 bootstrapper on the first Windows build | `Get-PSDrive C` |

Install the two largest pieces:

```powershell
winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--wait --quiet --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install --id Rustlang.Rustup
rustup default stable-msvc
```

**No extra audio SDK is required.** This was checked against the dependency tree for
`x86_64-pc-windows-msvc`, not assumed:

- `cpal` 0.18 uses WASAPI through the `windows` crate (0.62). WASAPI ships with Windows; there is no
  WASAPI SDK to install.
- ASIO, JACK, and PipeWire are optional features and are **off** in SONO. CPAL's ASIO path is only
  compiled when `CPAL_ASIO_DIR` is set, and that needs the Steinberg SDK — SONO does not set it.
- `rodio` 0.23 and `symphonia` 0.5 are pure Rust; no C codec library, no FFmpeg.

The C++ workload is nevertheless mandatory, for a different reason: `rusqlite` with `bundled` compiles
SQLite from source. If it is missing, the build stops with this, which has been reproduced while
preparing this checklist:

```text
Compiling libsqlite3-sys v0.41.0
error: failed to run custom build command for `libsqlite3-sys v0.41.0`
  error occurred in cc-rs: failed to find tool "lib.exe": No such file or directory (os error 2)
```

That message means "install the C++ workload", not "SONO's audio stack is broken".

## 2. Get the code

```powershell
git clone https://github.com/beyondthepitch12/SONO-MUSIC.git
cd SONO-MUSIC
git checkout milestone-3-playback
git rev-parse HEAD
npm ci
```

## 3. Build

### 3a. First: a dev build with visible logs (recommended for the audio checks)

```powershell
npm run desktop:dev
```

- The first run compiles the whole Rust tree: expect roughly 5–15 minutes on a laptop. Later runs are
  seconds.
- The SONO window opens by itself when the frontend and Rust are ready.
- This terminal prints the engine's diagnostics, including the line that proves the output device
  opened. Copy that line into your report.
- Close the window, then `Ctrl + C` in the terminal to stop the dev server.

### 3b. Then: the release build and installer

```powershell
npm run desktop:build
```

Expected artefacts:

| File | Purpose |
| --- | --- |
| `src-tauri\target\release\sono.exe` | The application binary |
| `src-tauri\target\release\bundle\nsis\SONO_0.1.0_x64-setup.exe` | Per-user installer (Tauri may add a suffix to the name) |

Record both paths and sizes. A `cargo build` on its own is not a packaged build, and a Linux build is
not a Windows result.

Note: the release build is a GUI-subsystem binary, so the `[sono] …` log lines from the engine do not
appear in a console. The UI still surfaces engine errors in the player bar, so the installed build
remains diagnosable — but if you need log-level detail, use 3a.

## 4. Launch

```powershell
# the built binary, directly
Start-Process .\src-tauri\target\release\sono.exe

# or the installer (installs per user, adds a Start menu entry named SONO)
Start-Process .\src-tauri\target\release\bundle\nsis\SONO_0.1.0_x64-setup.exe
```

Run steps 1–20 below against the **installed** build (that is what users get). Repeat the audio smoke
test in `npm run desktop:dev` if you need the log line.

## 5. Test material

You need a folder with at least three playable files: one MP3, one FLAC, one WAV. Your own music is
ideal. Optionally add one `.opus` file for step 15.

Optional: a deterministic 5-second 440 Hz WAV, useful for judging seek accuracy and duration.
A few seconds to generate:

```powershell
$rate = 44100; $seconds = 5; $freq = 440
$samples = $rate * $seconds
$data = New-Object byte[] ($samples * 2)
for ($i = 0; $i -lt $samples; $i++) {
  $v = [int16]([math]::Sin(2 * [math]::PI * $freq * $i / $rate) * 12000)
  $data[2 * $i] = [byte]($v -band 0xFF)
  $data[2 * $i + 1] = [byte](($v -shr 8) -band 0xFF)
}
$ms = New-Object System.IO.MemoryStream
$w = New-Object System.IO.BinaryWriter($ms)
$w.Write([Text.Encoding]::ASCII.GetBytes('RIFF')); $w.Write([int32](36 + $data.Length))
$w.Write([Text.Encoding]::ASCII.GetBytes('WAVEfmt ')); $w.Write([int32]16); $w.Write([int16]1); $w.Write([int16]1)
$w.Write([int32]$rate); $w.Write([int32]($rate * 2)); $w.Write([int16]2); $w.Write([int16]16)
$w.Write([Text.Encoding]::ASCII.GetBytes('data')); $w.Write([int32]$data.Length); $w.Write($data)
$w.Flush()
[IO.File]::WriteAllBytes("$env:USERPROFILE\Music\sono-test-tone-5s.wav", $ms.ToArray())
```

If that snippet misbehaves, skip it and use your own WAV — the snippet is convenience, not part of the
verification.

## 6. Smoke test: does sound come out (5 minutes)

Do these first. If any of them fails, the rest of the checklist is not worth running.

1. Launch SONO. Add the folder from step 5 and let the import finish.
2. Click the first track.
3. The player bar should show the title, artist, duration, and advancing position, and you should hear
   audio.
4. Press `Space`. Audio pauses. Press `Space` again. Audio resumes at the same position.
5. Drag the seek bar roughly to the middle and release. Audio continues from there.

## 7. Full checklist

| # | Step | Expected |
| --- | --- | --- |
| 1 | Add a folder and let the import finish | Tracks appear; durations look correct against the files |
| 2 | Click a track | Audio starts; title, artwork, and duration appear in the player bar and the now-playing panel |
| 3 | Watch the timeline for 10 seconds | Advances smoothly and matches the audio; no jumps, no frozen label |
| 4 | Press Pause, wait 2 s, press Play | Audio stops and resumes at the same position |
| 5 | Drag the seek bar to the middle and release | Audio continues from the new position; the elapsed label agrees |
| 6 | Click Next, then Previous within 3 seconds | Next plays the following track; Previous returns to the earlier one |
| 7 | Let a track play past 3 seconds, then press Previous | The same track restarts from 0:00 and keeps playing |
| 8 | Drag the volume slider, then press Mute, then Unmute | Level follows the slider; mute silences; unmute restores the level you set |
| 9 | Hover a track row, click "Add to queue" | The entry appears in the panel queue; playback is not interrupted |
| 10 | Click a different queue entry | That entry starts playing and is highlighted |
| 11 | Remove the playing entry from the queue | Playback stops, the player shows nothing playing, and no other track starts |
| 12 | Click Clear | The queue empties; playback stops |
| 13 | Let the last track play to its end | Status ends at the track's full duration; nothing auto-plays afterwards |
| 14 | Delete a file on disk, then use "Rescan library" | That row shows "Missing file"; the row cannot be played |
| 15 | (Optional) Add an Opus file and try to play it | The player reports that OPUS cannot be decoded; nothing pretends to play |
| 16 | While playing, change the default output device (Settings → System → Sound), or unplug headphones | Playback stops with a device message; pressing Play starts it again on the new device |
| 17 | Minimise the window while playing | Audio keeps playing; the timeline is correct when restored |
| 18 | Lock the screen (Win+L), wait 30 s, unlock | No crash; the player state is consistent with what you hear |
| 19 | Close the window | The process exits; SONO disappears from the volume mixer (Settings → System → Sound → Volume mixer) |
| 20 | Start SONO again | Opens cleanly. The library is still there; the queue is empty, which is expected |

## 8. Reading the diagnostics

| What you see | Meaning |
| --- | --- |
| `[sono] audio output opened: 48000 Hz, 2 channels, F32` (dev build) | The output device opened. This is the line that proves WASAPI accepted the stream |
| `[sono] the audio worker could not start: …` (dev build) | The audio thread could not be spawned; report the text verbatim |
| Player bar: "No audio output device is available: …" | WASAPI found no usable device, or the default device is disabled |
| Player bar: "SONO cannot decode OPUS files yet, so "…" cannot play." | Format gating working as designed, not a bug |
| Player bar: "The file for "…" is missing. Rescan the folder…" | The track is marked missing by a scan |
| Player bar: "The file for "…" could not be read: …" | Permissions or the file disappeared after import |
| Player bar: "… could not be decoded: …" | The decoder rejected the file (corrupt or truncated) |
| Player bar: "Playback needs the SONO desktop app…" | The UI is running in a browser, not in the Tauri window |

## 9. Known limitations in this build (not bugs)

- There is a short gap between tracks; gapless playback is not implemented.
- No shuffle, no repeat, no crossfade, no equaliser.
- The queue is not saved: it is empty after a restart by design in this milestone.
- The Windows media overlay and hardware media keys do not control SONO yet (no Media Session/SMTC).
- Opus, Speex, APE, WavPack, Musepack, and raw ADTS `.aac` are catalogued but not playable.

## 10. Result table

| Date | Windows version | Build result | Steps passed | Failures | Tester |
| --- | --- | --- | --- | --- | --- |
| — | — | Not run | — | — | — |

When you report a failure, include: the step number, what you saw, whether it reproduces, the file
format, whether it was the installed build or `desktop:dev`, and any message from the player bar or the
dev terminal.
