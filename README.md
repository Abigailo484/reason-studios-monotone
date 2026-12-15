<h1 align="center">Reason Studios Monotone - Monophonic Bass and Lead Synthesizer for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-0a65c2?style=flat&labelColor=161b22" alt="Release 2026"></p>

<p align="center"><i>Reason Studios Monotone - monophonic synthesizer, bass synth plugin, lead synth, single-note workflow</i></p>

<p align="center"><img src="./assets/cover.png" alt="Reason Studios Monotone on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Windows Install Guide</h2>

<p align="center">
  <a href="https://abigailo484.github.io/reason-studios-monotone/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a Legato Glide mode to the Note section so overlapping notes slide without retriggering the envelope.
* Fixed an audio dropout that occurred when switching filter types while the arpeggiator was running at high tempo.
* Improved CPU efficiency of the sub oscillator path, cutting idle load by roughly 18 percent on multi-core systems.
* Added MIDI CC mapping for Glide Time and Sub Level, saved with the project rather than the device defaults.
* Removed the legacy VST 2 installer option, leaving VST 3 and the Reason Rack Plugin as the supported formats.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.3 | 2026-02-17 | Legato Glide mode, sub oscillator CPU fix, MIDI CC mapping |
| 2026.2 | 2026-01-08 | Filter type modulation, envelope retrigger fix, arp sync |
| 2026.1 | 2025-12-02 | Preset browser refresh, faster project load, high DPI scaling |
| 2025.4.1 | 2025-10-21 | Crash fix on sample rate change, Windows 11 audio driver update |
| 2025.4 | 2025-09-15 | New lead presets, glide curve editor, undo history expansion |

## Core features

* Single-note monophonic voice architecture with last-note priority and configurable retrigger behavior.
* Subtractive signal path with two oscillators, sub oscillator, noise source, and a selectable ladder or state-variable filter.
* Dedicated Glide and Legato controls for slides between consecutive notes.
* Built-in arpeggiator and note repeat synchronized to host tempo.
* Filter envelope, amplitude envelope, and modulation routing with per-parameter depth knobs.
* Preset browser organized by category, with user folders stored under the Reason user data directory.
* Runs as a VST 3 plugin or inside the Reason Rack Plugin on Windows 10 and 11.
* MIDI learn for on-screen controls, retained per project.

## Migration from previous versions

Version 2026.3 drops VST 2 support and stores MIDI CC mappings inside the project file instead of the device defaults, so mappings created in 2025.x releases will not carry over automatically. The preset file format is unchanged, and existing patches load without conversion. The Glide Time parameter now defaults to a shorter value, which may slightly change the sound of older patches that relied on the previous default.

Before upgrading, copy your preset folder and any exported MIDI mapping files from the Reason user data directory to a separate location. Install 2026.3 over the existing installation, then reopen your projects and re-assign CC mappings in the Note section. If you need to roll back, the 2025.4.1 installer remains available and will read the same preset files.

## FAQ

### Does Monotone retrigger the envelope when notes overlap?
​
By default the envelope retriggers on each new note. Enable Legato in the Note section to keep the envelope running and only update pitch, which is what most slide-style bass lines expect.
​
### Can I use the arpeggiator without a hardware keyboard?

Yes. The arpeggiator follows incoming MIDI from the host, so notes drawn directly in the piano roll trigger the pattern at project tempo.

### Where are my presets stored after the 2026 update?

Presets remain in the Reason user data directory under the Monotone folder. The 2026.3 installer does not move or overwrite this folder.

### Why did my MIDI CC mapping stop working after upgrading?

Mappings are now saved with each project instead of the device. Open the Note section, re-learn the CC for Glide Time or Sub Level, and save the project once.

## Notes

Reason Studios Monotone is a product of Reason Studios AB. Windows is a trademark of Microsoft Corporation. VST is a trademark of Steinberg Media Technologies GmbH. All other trademarks belong to their respective owners.

<!-- m:66fe99bb74 -->
