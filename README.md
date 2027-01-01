# TrueKeYs Swingers Edition · CNF Stable

**CNF 2.0 is now the priority runner for development and testing.** RC4.3 remains the stable baseline for future changes.

In-game testing has been limited so far. All functions tested on CNF 2.0 have worked as expected.

![Swingers Edition](installer/res/logo/swinger-edition.png)

## Supported build

**Windows x64 · CNF 2.0 (`ee424ca0e9`) · Game 1.0.2.1 · TrueKeys 0.7.1**

[Download Windows x64](https://github.com/bencrow7-cpu/truekeys/releases/download/cnf-rc4.3-installer1/TrueKeys-CNF-RC4.3-Installer1-Windows-x64.zip) · [Source ZIP](https://github.com/bencrow7-cpu/truekeys/archive/refs/tags/cnf-rc4.3-installer1.zip) · [SHA-256](https://github.com/bencrow7-cpu/truekeys/releases/download/cnf-rc4.3-installer1/SHA256SUMS.txt)

**Optional CNF Owned Add-on v0.0.3** — If `bin\avrt.dll` is missing, setup asks before installing [LinkLinLink’s add-on](https://github.com/LinkLinLink/cnf-owned-addon/releases/tag/v0.0.3). **No** (default) installs TrueKeys alone. **Yes** adds support for the Ultimate Edition Upgrade and Vice City Pack by changing local license checks. Use only for content you own. The add-on may write `logs\cnf-owned-addon.log` independently of TrueKeys. **Cancel** leaves files unchanged. A supported existing add-on is preserved. Unknown DLLs stop installation.

[Installation and recovery](docs/STABLE.md) · [Baseline bindings](config/truekeys-stable.ini) · [Checksums](docs/STABLE.md#verification)

The CNF build keeps the Swingers controls, native mouse look, in-game rebinding and RC4.2 prompt corrections. TrueKeys startup logs, runtime logs and diagnostics are disabled.

## Build

The `stable` branch contains the RC4.3 [runtime](crates/runtime/src/cnf.rs), [controls](crates/controls), [desktop editor](installer) and [CNF setup](setup). Start with the [build instructions](BUILD-NOTES.txt). The active [Swingers profile](config/truekeys-stable.ini) matches the installer payload.

**Stable installer update 1** bundles the optional add-on and includes its [source and license](vendor/cnf-owned-addon). **Restore original files** removes installer-added copies and restores pre-existing files. Working RC4.3 installations need no reinstall. [Previous release](https://github.com/bencrow7-cpu/truekeys/releases/tag/cnf-rc4.3).

> [!IMPORTANT]
> [Baseline 1.0](https://github.com/bencrow7-cpu/truekeys/releases/tag/baseline-1.0) is for VODKA only. Keep the shared `bin\avrt.dll` in place when upgrading CNF.

## Credits and license

Forked from [FiveNine/truekeys](https://github.com/FiveNine/truekeys). Thanks to all upstream contributors, including ClearW0lf (editor foundation) and Night6767 (research). CNF support incorporates work from [nevardasilva](https://github.com/nevardasilva/cnf-truekeys) and [DemNgheTiengMua](https://github.com/nevardasilva/cnf-truekeys/pull/5). [GNU GPL v3.0](LICENSE) and [third-party notices](THIRD-PARTY.md) apply. [Report issues](https://github.com/bencrow7-cpu/truekeys/issues) · [All releases](https://github.com/bencrow7-cpu/truekeys/releases).

