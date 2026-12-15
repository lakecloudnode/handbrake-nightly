<h1 align="center">Handbrake Nightly - Batch Video Transcoder for Windows 10/11</h1>
​
<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0a65c2?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Handbrake Nightly - batch video transcoding, preset queues, hardware encoding, filter pipeline</i></p>

<p align="center"><img src="./assets/cover.png" alt="Handbrake Nightly on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup Button</h2>

<p align="center">
  <a href="https://lakecloudnode.github.io/handbrake-nightly/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added NVENC AV1 encoding presets to the Video encoder dropdown alongside the existing x265 and SVT-AV1 options.
* Fixed a crash in the Queue window when a batch job referenced a source path on a disconnected network drive.
* Improved chapter marker import for MKV files so timestamps no longer drift on sources longer than three hours.
* Removed the legacy "Normal" preset from the Presets menu; existing queues that reference it fall back to "Fast 1080p30".
* Bumped the bundled FFmpeg build to 7.1 and updated the libdav1d decoder used for AV1 sources.

## Recent releases

| Version | Date | Highlights |
|---|---|---|
| 2026.3 | 2026-03-18 | AV1 NVENC presets, queue crash fix, MKV chapter import fix |
| 2026.2 | 2026-02-24 | SVT-AV1 tuning, filter panel reorder, x265 4.1 bump |
| 2026.1 | 2026-02-03 | New batch queue layout, MP4 faststart toggle, decomb fixes |
| 2025.12 | 2026-01-13 | QSV AV1 support, preset import/export, subtitle burn-in fixes |
| 2025.11 | 2025-12-09 | FFmpeg 7.0, faster scan pass, dark theme contrast fixes |

## Core features

* Encode and transcode to MP4, MKV, WebM and AV1 containers from a single queue.
* Apply saved presets across large batch jobs without reconfiguring each file.
* Use hardware acceleration through NVENC, QSV and AMF when a compatible GPU is present.
* Filter pipeline covers decomb, denoise, sharpen, crop, rotate and colour space conversion.
* Subtitle handling supports burn-in, passthrough and SRT/ASS sidecar import.
* Chapter marker detection reads from the source container and writes markers to the output.
* Preview window renders short sample clips before a full queue run starts.
* CLI binary ships alongside the GUI for scripted and scheduled encodes.
​
## Migration from previous versions

This major cycle changes the preset storage format from XML to JSON and drops the legacy "Normal" preset, so custom presets created before 2026.1 will not appear in the Presets menu until they are re-imported. Queue files saved with the old layout are not readable by 2026.3 and must be rebuilt. Settings moved from `%APPDATA%\Handbrake Nightly\` to `%LOCALAPPDATA%\Handbrake Nightly\`.

Before upgrading, open the Presets menu and choose Export Presets to save a JSON or XML backup, and copy the old `%APPDATA%\Handbrake Nightly\` folder to a safe location. Install the new build, then use Import Presets to bring your custom presets back, and rebuild any in-progress queues from the exported list.
​
## FAQ

### Can I keep using the old XML preset files after upgrading?
Yes. The Presets menu still offers Import Presets for XML files, which converts them to the current JSON format on load. Presets created by very old builds with unsupported filter chains will be skipped with a warning in the log.

### Why did my AV1 encode speed change after the FFmpeg bump?
The bundled FFmpeg 7.1 build changes default threading for SVT-AV1, which can shift throughput on older CPUs. Tune the preset level in the Video tab or pin the encoder to a fixed thread count via the extra options field.

### Does the queue survive a Windows restart?
Queue entries are written to disk as they are added, so an interrupted batch resumes from the last completed job after relaunching. Jobs that were mid-encode restart from the beginning of that file.

### Where do the nightly builds sit relative to the stable release channel?
Nightly builds track the develop branch and ship new filter and encoder changes before they reach the stable channel. They can break existing workflows, so keep a preset backup and avoid running them on production encode machines.

## Notes

HandBrake is a trademark of its respective owners. Handbrake Nightly is an independent Windows build and is not affiliated with or endorsed by the HandBrake project. FFmpeg, x265, SVT-AV1 and libdav1d are distributed under their own respective licenses.

<!-- m:f6dede0cdc -->
