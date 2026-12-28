# Stable branch

[Production profile and control changes](docs/STABLE.md) · [Active stable configuration](config/truekeys-stable.ini)

The 1.1 Windows download includes the confirmed RC3 and RC4 changes from [stable build f3c27d8](https://github.com/bencrow7-cpu/truekeys/actions/runs/52198548457). Production logging is off. The original Baseline 17 package remains available for rollback.

# TrueKeYs Swingers Edition

![Approved neon logo](installer/res/logo/swinger-edition.png)

Native keyboard/mouse control mapping for the supported game build. **Active development: VODKA.** New runner support is deferred.

> [!WARNING]
> **LMB (Larp More Better) runner compatibility is currently broken following recent project changes.** A compatibility fix and in-game verification are required before LMB can be supported again. Use VODKA for the current release. The legacy LMB/Both installer paths remain for compatibility and restoration purposes; their presence does not mean LMB gameplay works.

## Download — 1.1 Stable for VODKA

**[Download precompiled Windows x64 ZIP](https://github.com/bencrow7-cpu/truekeys/releases/download/swingers-edition-v1.1.0/TrueKeYs-Swingers-Edition-1.1-Windows-x64.zip)** · [Windows guide](docs/WINDOWS-USER-GUIDE.md) · [Current controls](docs/STABLE.md) · [SHA-256](https://github.com/bencrow7-cpu/truekeys/releases/download/swingers-edition-v1.1.0/TrueKeYs-Swingers-Edition-1.1-Windows-x64.zip.sha256)

## Official releases
- **1.1 Stable** · [Release notes](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.1.0) · [Original Baseline 17 rollback ZIP](https://github.com/bencrow7-cpu/truekeys/releases/download/swingers-edition-v1.1.0/TrueKeYs-Swingers-Edition-1.1-Original-Baseline17-Windows-x64.zip). Standing TV entry with the left mouse button remains unresolved.
- **1.0 — Baseline 15:** [original verified Windows x64 package and mapping cheat sheet](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.0.0), preserved unchanged.

## Current functionality
- Contextual Bindings labels, search, and coordinated remapping; F4 VISE and Backspace input recovery.
- Accepted native melee, defense, throwing, firearm handling and household interactions from Baseline 16.
- RC6-confirmed native menu direction correction, alternate VODKA profile recognition and editor save/close protection.
- Safe target checks, backup/restoration, optimized Windows build and exact shared INI.

Standing TV LMB entry is unresolved; use a physical controller to enter the interaction where available. Aimed firearm strikes and melee-equipped V door kicks are excluded objectives, and additional runner development is deferred. Prior evidence is documented rather than presented as newly verified on the production build.

## Development standard
Consolidate material improvements, preserve existing bindings, run full automated regression gates, and perform only focused in-game tests for changes. No repeated speculative builds. Diagnostic builds are separate from production releases, and deferred issues are reopened only when actionable evidence appears.

Read the [current development roadmap](docs/FINAL-RELEASE-REQUIREMENTS.md) and [fork changelog](docs/CHANGELOG.md). Release-candidate testing is closed.

See [Baseline 16](docs/BASELINE-16.md), [control evidence](docs/V1.1-CONTROL-EVIDENCE.md), [action research](docs/RC13-ACTION-RESEARCH.md), [historical mapping cheat sheet](docs/BINDINGS-CHEAT-SHEET.md) and [optimized Windows Actions](https://github.com/bencrow7-cpu/truekeys/actions). The shipped 1.1 INI is the exact authoritative mapping. Extract all files together, independently back up custom bindings, close the game and avoid concurrent input mappers.

## Verification and source

The published Windows build uses [exact source `e87fa484054c`](https://github.com/bencrow7-cpu/truekeys/tree/e87fa484054c50651e910f75de3585098d862758) and [successful CI](https://github.com/bencrow7-cpu/truekeys/actions/runs/52041103577). 610 runtime/control tests passed across development and production configurations, alongside editor, installer, package and frozen-helper checks. RC6 owner results: 7 pass / 2 fail / 4 skip; final production binary not independently gameplay-tested. ZIP SHA-256: `f1cee748fc4d426b336ac602169dddf4105743c24babb6c2af4a4f1012e54f50`. `main` now contains the released code plus updated online documentation; the frozen release tag and ZIP remain unchanged.

## Credits and license

Forked from [FiveNine/truekeys](https://github.com/FiveNine/truekeys). Thanks to all upstream contributors, including ClearW0lf (editor foundation) and Night6767 (research). [GNU GPL v3.0](LICENSE) and [third-party notices](THIRD-PARTY.md) apply. [Report issues](https://github.com/bencrow7-cpu/truekeys/issues) · [All releases](https://github.com/bencrow7-cpu/truekeys/releases).
