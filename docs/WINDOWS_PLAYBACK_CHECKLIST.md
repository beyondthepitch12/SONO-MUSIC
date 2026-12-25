# Windows playback checklist

**Status: partly run.** The five Windows system-volume steps (8, 8a, 8b, 8c, 8d) passed on a real
Windows laptop against build `ad18b1b` on 2026-12-25. Every other step in section 6 is still unrun.
Status is recorded per step in the table in section 6, and section 9 separates what hardware testing
proved from what CI and the automated tests prove.

What this checklist is for: proving that a Windows machine produces sound from SONO, and that the
transport controls behave. Automated tests already cover the queue, the state machine, the decoder, and
every error path — they cannot cover WASAPI, a real speaker, or a real device change. A green CI run is
not audio verification: it proves the code compiles on Windows and the installer builds, nothing more.

## 0. What you are testing

| Item | Value |
| --- | --- |
| Branch | `milestone-3-playback` |
| Build under test | `ad18b1b` — the CI artifact from the Windows installer run [51738392397](https://github.com/beyondthepitch12/SONO-MUSIC/actions/runs/51738392397) |
| Steps verified on hardware | 8, 8a, 8b, 8c, 8d (the Windows system-volume group) — see section 6 |
| Steps not yet run | 1–7 and 9–20 |
| Earlier playback commit | `feb43e7659ccee2e637f032a516f2731d131adf1` (queue, session, and decoder code); its checklist steps are still unrun |
| Later commits | Documentation and CI only, so the branch head is newer than the build that was tested |
| Pull request | <https://github.com/beyondthepitch12/SONO-MUSIC/pull/3> |
| Version | 0.1.0 |

There are two ways to get a build. **Path A needs nothing installed on your machine** and is what you
want. Path B compiles locally and is the fallback.

| | Path A — GitHub Actions artifact | Path B — local build |
| --- | --- | --- |
| Install required | none (a browser, or the `gh` CLI) | ~4 GB: MSVC build tools, Rust, Node 24 |
| Time | download only | 10–20 minutes |
| Build host | GitHub-hosted Windows Server 2022 | your laptop |
| Same binary? | yes, built from this branch | rebuilt from the same lockfiles |

Neither path tests audio. Compilation and packaging cannot prove that WASAPI reaches a speaker;
sections 5 and 6 below are what does.

## 1. Path A — download the CI build

The `Windows installer` workflow (`.github/workflows/windows-installer.yml`) builds the NSIS installer
on a Windows runner and uploads it as an artifact. It runs on every push to `milestone-3-playback` that
touches something other than documentation.

### A1. Find the run

In the browser: repository → **Actions** → **Windows installer** → the newest run on
`milestone-3-playback`. The run title shows the commit subject, and the artifact name contains the
short SHA.

With the `gh` CLI, from any directory:

```powershell
gh run list --repo beyondthepitch12/SONO-MUSIC --workflow windows-installer.yml --branch milestone-3-playback --limit 5
```

### A2. Download the artifact

In the browser: open the run → **Artifacts** → `sono-windows-x64-<short-sha>`.

With `gh` (`RUN_ID` from A1 — `gh` can prompt for a repository, so pass `-R`):

```powershell
gh run download RUN_ID --repo beyondthepitch12/SONO-MUSIC --dir .\sono-ci
Get-ChildItem -Recurse .\sono-ci
```

You should see four files:

| File | What it is |
| --- | --- |
| `SONO_0.1.0_x64-setup.exe` | NSIS installer, per-user, Start menu entry `SONO` |
| `sono.exe` | Portable binary — runs without installing |
| `SHA256SUMS.txt` | Checksums for both executables |
| `BUILD-INFO.txt` | Commit, run URL, and the note that audio was not tested |

### A3. Verify the download

```powershell
Get-Content .\sono-ci\sono-windows-x64-*\SHA256SUMS.txt
Get-FileHash .\sono-ci\sono-windows-x64-*\*.exe -Algorithm SHA256 | Select-Object Hash, Path
```

The hashes must match. `BUILD-INFO.txt` must name the commit printed in the run summary — if it names a
different commit, stop and report it.

### A4. Run it

```powershell
# portable: no install, fastest way to iterate
Start-Process .\sono-ci\sono-windows-x64-*\sono.exe

# or the installer
Start-Process .\sono-ci\sono-windows-x64-*\SONO_0.1.0_x64-setup.exe
```

Windows will warn that the publisher is unknown, because the build is not code-signed: choose **More
info → Run anyway**. That is expected and is not a defect in the build.

Artifacts expire after 14 days. If the run you need is gone, ask for a rebuild — any push to the branch
produces a new one.

## 2. Path B — build it on your machine (fallback)

Use this only if Path A is unavailable, or if you need the `[sono] …` engine log lines, which the
release build does not print.

### B1. Prerequisites

| Requirement | Why SONO needs it | Check |
| --- | --- | --- |
| Windows 10 1809+ or Windows 11, x64 | Tauri 2 and WASAPI targets | `winver` |
| Visual Studio 2022 Build Tools, workload **Desktop development with C++** (MSVC v143 + Windows 10/11 SDK) | `rusqlite` compiles SQLite from C source with `cc`, the Windows API crates need the SDK import libraries, and Tauri needs `link.exe` | `cl.exe` and `link.exe` resolve in a *Developer PowerShell* |
| Rust, MSVC toolchain, 1.87 or newer | `rust-version = 1.87` because of rodio 0.23 | `rustc -V` and `rustup show` (host must contain `msvc`) |
| WebView2 runtime | Tauri renders the UI with it; preinstalled on Windows 11 and current Windows 10 | `Get-ItemProperty 'HKLM:\SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}'` |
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

### B2. Get the code

Verify that the code you build is the code that was reviewed. The `git diff` command must list files
under `docs/` and `.github/` only; if it lists anything else, stop and report it.

```powershell
git clone https://github.com/beyondthepitch12/SONO-MUSIC.git
cd SONO-MUSIC
git checkout milestone-3-playback
git rev-parse HEAD

git diff --name-only feb43e7659ccee2e637f032a516f2731d131adf1 HEAD
# expected: docs/ and .github/ only

npm ci
```

### B3. Build

For the engine's log lines (`[sono] audio output opened: …`), use the dev build:

```powershell
npm run desktop:dev
# first compile 5-15 minutes; close the window, then Ctrl+C
```

For the installer and portable binary:

```powershell
npm run desktop:build
```

| File | Purpose |
| --- | --- |
| `src-tauri\target\release\sono.exe` | The application binary |
| `src-tauri\target\release\bundle\nsis\SONO_0.1.0_x64-setup.exe` | Per-user installer (Tauri may add a suffix to the name) |

The release build is a GUI-subsystem binary, so the `[sono] …` lines do not appear in a console. The UI
still surfaces engine errors in the player bar.

### B4. Launch

```powershell
Start-Process .\src-tauri\target\release\sono.exe
Start-Process .\src-tauri\target\release\bundle\nsis\SONO_0.1.0_x64-setup.exe
```

## 3. Run the checks on the installed build

Run section 5 (smoke test) and then section 6 (full checklist) against the **installed** build,
because that is what users get. If an error appears that you cannot explain from the player bar,
repeat the audio smoke test with `npm run desktop:dev` (Path B), where the engine prints its
diagnostics that section 7 explains.

## 4. Test material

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

## 5. Smoke test: does sound come out (5 minutes)

Do these first. If any of them fails, the rest of the checklist is not worth running.

1. Launch SONO. Add the folder from section 4 and let the import finish.
2. Click the first track.
3. The player bar should show the title, artist, duration, and advancing position, and you should hear
   audio.
4. Press `Space`. Audio pauses. Press `Space` again. Audio resumes at the same position.
5. Drag the seek bar roughly to the middle and release. Audio continues from there.

## 6. Full checklist

Every row carries its own result. `PASS` means it was seen on the Windows laptop recorded in the result
table; `not run` means nobody has executed it yet, and no claim is made about it.

| # | Step | Expected | Result |
| --- | --- | --- | --- |
| 1 | Add a folder and let the import finish | Tracks appear; durations look correct against the files | not run |
| 2 | Click a track | Audio starts; title, artwork, and duration appear in the player bar and the now-playing panel | not run |
| 3 | Watch the timeline for 10 seconds | Advances smoothly and matches the audio; no jumps, no frozen label | not run |
| 4 | Press Pause, wait 2 s, press Play | Audio stops and resumes at the same position | not run |
| 5 | Drag the seek bar to the middle and release | Audio continues from the new position; the elapsed label agrees | not run |
| 6 | Click Next, then Previous within 3 seconds | Next plays the following track; Previous returns to the earlier one | not run |
| 7 | Let a track play past 3 seconds, then press Previous | The same track restarts from 0:00 and keeps playing | not run |
| 8 | Drag the volume slider and watch the Windows volume flyout (click the speaker in the tray) | The Windows level moves with the slider **while the pointer is still down**, and the slider stays under the pointer without jumping back | **PASS** |
| 8a | Open Settings → System → Sound and move the Windows master volume with the mouse wheel over the tray icon | SONO's slider follows within about a quarter of a second, and SONO does not write the value back | **PASS** |
| 8b | Note the Windows level, then quit and reopen SONO | The slider shows the Windows level; the machine's volume does not change when SONO starts | **PASS** |
| 8c | Press Mute in SONO, then check the tray icon | Windows shows muted and every application is silent; Unmute restores the same level | **PASS** |
| 8d | While muted, drag the volume slider | SONO unmutes and plays at the level dragged to | **PASS** |
| 9 | Hover a track row, click "Add to queue" | The entry appears in the panel queue; playback is not interrupted | not run |
| 10 | Click a different queue entry | That entry starts playing and is highlighted | not run |
| 11 | Remove the playing entry from the queue | Playback stops, the player shows nothing playing, and no other track starts | not run |
| 12 | Click Clear | The queue empties; playback stops | not run |
| 13 | Let the last track play to its end | Status ends at the track's full duration; nothing auto-plays afterwards | not run |
| 14 | Delete a file on disk, then use "Rescan library" | That row shows "Missing file"; the row cannot be played | not run |
| 15 | (Optional) Add an Opus file and try to play it | The player reports that OPUS cannot be decoded; nothing pretends to play | not run |
| 16 | While playing, change the default output device (Settings → System → Sound), or unplug headphones | Playback stops with a device message; pressing Play starts it again on the new device | not run |
| 17 | Minimise the window while playing | Audio keeps playing; the timeline is correct when restored | not run |
| 18 | Lock the screen (Win+L), wait 30 s, unlock | No crash; the player state is consistent with what you hear | not run |
| 19 | Close the window | The process exits; SONO disappears from the volume mixer (Settings → System → Sound → Volume mixer) | not run |
| 20 | Start SONO again | Opens cleanly. The library is still there; the queue is empty, which is expected | not run |

## 7. Reading the diagnostics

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

## 8. Known limitations in this build (not bugs)

- There is a short gap between tracks; gapless playback is not implemented.
- No shuffle, no repeat, no crossfade, no equaliser.
- The queue is not saved: it is empty after a restart by design in this milestone.
- The Windows media overlay and hardware media keys do not control SONO yet (no Media Session/SMTC).
- Opus, Speex, APE, WavPack, Musepack, and raw ADTS `.aac` are catalogued but not playable.

## 9. What is verified, and how

Three kinds of evidence, kept apart on purpose:

| Layer | What it proves | Where it ran | Result for `ad18b1b` |
| --- | --- | --- | --- |
| Automated tests | Queue, session state machine, decoder, seek, and the volume state machine against a fake endpoint — Rust 116 tests, Vitest 129 tests | Linux, local and CI | PASS |
| Build checks | `cargo fmt`, Clippy with `-D warnings`, typecheck, ESLint, Vite build | Linux CI, run [51738400072](https://github.com/beyondthepitch12/SONO-MUSIC/actions/runs/51738400072) | PASS |
| Windows compile and packaging | The Core Audio code compiles against `windows 0.62.2`, and the NSIS installer builds | GitHub Windows runner, run [51738392397](https://github.com/beyondthepitch12/SONO-MUSIC/actions/runs/51738392397) | PASS — the log shows `Compiling windows v0.62.2`, and the artifact's `BUILD-INFO.txt` names `ad18b1b` |
| **Hardware verification** | A real WASAPI endpoint moves with the slider, mirrors external changes, survives a restart, and mutes | Your Windows laptop | **PASS for steps 8, 8a, 8b, 8c, 8d. No other step has been run** |

What each layer cannot tell you:

- The automated volume tests drive a fake endpoint. They prove the rules — one gain stage, adopt without
  writing, mirror external changes, fall back when the endpoint disappears — not that Core Audio on your
  machine behaves the way the fake does.
- A green Windows CI run proves the code compiles for Windows and the installer packages. It never opens a
  speaker, a device, or a volume flyout.
- The hardware run proves steps 8–8d on one machine on one Windows version. It says nothing about steps
  1–7 or 9–20, and nothing about other machines, audio devices, or Windows versions.

### Results reported from the hardware run

| Test | Step | Observed |
| --- | --- | --- |
| Continuous volume drag | 8 | The Windows volume flyout responds while SONO's slider is being dragged |
| External volume synchronization | 8a | Changing the volume through Windows updates SONO's slider |
| Restart persistence | 8b | Restarting SONO does not change the existing Windows volume |
| Mute synchronization | 8c | Muting through SONO also mutes Windows |
| Volume adjustment while muted | 8d | Adjusting SONO's slider while muted is accepted and the chosen level is kept for unmute |

One detail of row 8d was not recorded: the row asks for SONO to clear the mute as soon as the slider
moves. The report confirms the level is accepted and keeps its value until unmute, but not whether the
tray icon left the muted state during the drag. If it did not, that is a defect to file, not a wording
change here.

## 10. Result table

| Date | Windows version | Build result | Steps passed | Failures | Tester |
| --- | --- | --- | --- | --- | --- |
| 2026-12-25 | not recorded | Installed from the CI artifact of `ad18b1b` (run 51738392397) | 8, 8a, 8b, 8c, 8d — 5 steps | none | Project owner, manual run on their Windows laptop |
| — | — | Steps 1–7 and 9–20 | — | still unrun | — |

When you report a failure, include: the step number, what you saw, whether it reproduces, the file
format, whether it was the installed build or `desktop:dev`, and any message from the player bar, the
dev terminal, or the GitHub Actions log.
