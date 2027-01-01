# TrueKeYs Swingers Edition · CNF Stable

**CNF 2.0 is now the priority runner for development and testing.** RC4.3 remains the stable baseline for future changes.

In-game testing has been limited so far. All functions tested on CNF 2.0 have worked as expected.

![Swingers Edition](installer/res/logo/swinger-edition.png)

## Supported build

**Windows x64 · CNF 2.0 (`ee424ca0e9`) · Game 1.0.2.1 · TrueKeys 0.7.1**

[Download Windows x64](https://github.com/bencrow7-cpu/truekeys/releases/download/cnf-rc4.3/TrueKeys-CNF-RC4.3-Windows-x64.zip) · [RC4.3 source](https://github.com/bencrow7-cpu/truekeys/releases/download/cnf-rc4.3/TrueKeys-CNF-RC4.3-Source.zip) · [SHA-256](https://github.com/bencrow7-cpu/truekeys/releases/download/cnf-rc4.3/SHA256SUMS.txt)

[Installation and recovery](docs/STABLE.md) · [Baseline bindings](config/truekeys-stable.ini) · [Checksums](docs/STABLE.md#verification)

The CNF build keeps the Swingers controls, native mouse look, in-game rebinding and RC4.2 prompt corrections. TrueKeys startup logs, runtime logs and diagnostics are disabled.

## Build

The `stable` branch contains the RC4.3 [runtime](crates/runtime/src/cnf.rs), [controls](crates/controls), [desktop editor](installer) and [CNF setup](setup). Start with the [build instructions](BUILD-NOTES.txt). The active [Swingers profile](config/truekeys-stable.ini) matches the installer payload.

The [RC4.3 release](https://github.com/bencrow7-cpu/truekeys/releases/tag/cnf-rc4.3) predates this source import. For the released code, use this branch or the attached **TrueKeys-CNF-RC4.3-Source.zip**. GitHub’s automatic archives for that original tag still point to the earlier VODKA tree.

> [!IMPORTANT]
> [Baseline 1.0](https://github.com/bencrow7-cpu/truekeys/releases/tag/baseline-1.0) is for VODKA only. Keep the shared `bin\avrt.dll` in place when upgrading CNF.

## Credits and license

Forked from [FiveNine/truekeys](https://github.com/FiveNine/truekeys). Thanks to all upstream contributors, including ClearW0lf (editor foundation) and Night6767 (research). CNF support incorporates work from [nevardasilva](https://github.com/nevardasilva/cnf-truekeys) and [DemNgheTiengMua](https://github.com/nevardasilva/cnf-truekeys/pull/5). [GNU GPL v3.0](LICENSE) and [third-party notices](THIRD-PARTY.md) apply. [Report issues](https://github.com/bencrow7-cpu/truekeys/issues) · [All releases](https://github.com/bencrow7-cpu/truekeys/releases).

