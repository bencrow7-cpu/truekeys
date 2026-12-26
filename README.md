# TrueKeYs Swingers Edition

![TrueKeYs Swingers Edition — approved neon logo](https://raw.githubusercontent.com/bencrow7-cpu/truekeys/swingers-edition-v1.0.0/installer/res/logo/swinger-edition.png)

**A modified edition of TrueKeys focused on practical native keyboard and mouse gameplay, context-aware control mapping, and a unified Windows installer for VODKA and Larpmorebetter (LMB).**

## Download — official v1.0.0

**[Download precompiled Windows x64 ZIP](https://github.com/bencrow7-cpu/truekeys/releases/download/swingers-edition-v1.0.0/TrueKeYs-Swingers-Edition-RC12-Windows-x64.zip)**

- [Release page, notes and checksum](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.0.0)
- [Windows installation and usage guide](docs/WINDOWS-USER-GUIDE.md)
- [Complete Baseline 15 keyboard and mouse mapping cheat sheet](docs/BINDINGS-CHEAT-SHEET.md)

**Stable:** Baseline 15 (R53). The ZIP retains its original RC12 filename, because the exact tested package was promoted without a rebuild. The game is not included.

## What this mod changes

| Area | Swingers Edition |
|---|---|
| Gameplay | Context-sensitive native keyboard and mouse mappings, melee light/heavy attacks, grapple and throwing refinements, defense, firearm aiming and related controls |
| VISE | F4 opens/closes the overlay; Backspace navigates submenus or exits with gameplay input restored |
| Installer | VODKA, Larpmorebetter and Both runners shared mode; disk-based recognition before launch, remembered paths and safe target checks |
| Bindings | Searchable action descriptions, actual configured conditional mappings, editable bindings and runtime reload |
| Settings | Shared settings/profiles, protected pending native edits, obsolete-backup cleanup and verified restoration procedures |
| Production | Suppressed unnecessary diagnostic logging, modular runner adapters, compact verified Windows x64 distribution and approved Swingers Edition branding |

See [all mod changes](docs/CHANGELOG.md).

## Installation

1. Download the verified ZIP and extract **all** files to one folder.
2. Close the game and both runners. Independently back up custom bindings, profiles and restoration data. The installed version can replace the active INI with R53 defaults.
3. Run `truekeys.exe`, select VODKA, Larpmorebetter or Both runners, and select the correct game/runner folders.
4. Use Check (read-only) to verify the target and resolve any input-ownership conflicts before installation. Use [the Windows guide](docs/WINDOWS-USER-GUIDE.md) for updating, restoring and removing obsolete backups.
5. Open Bindings/Settings to verify the selected shared directory, then launch through your normal runner.

Requires your own copy of the supported game build, Windows x64 and a compatible runner. Both runners is a shared installation mode, not a third runner. Other runners/platforms are not verified by this release.

## Project objectives

- Preserve reliable native keyboard/mouse gameplay and approved controls.
- Make context-dependent game functions easy to understand and remap without manually relocating unrelated native inputs.
- Maintain safe, reversible installation and settings across supported runners.
- Keep production diagnostic overhead low and distributions reproducible.
- Support future runner additions without breaking the current two-runner workflow.

**Current stable scope:** 12 of 13 original milestones accepted (92% by milestone count; one deferred). The post-release Bindings Editor overhaul is a separate milestone, not part of v1.0.0.

**Candidate ready for manual testing:** RC13/R54 — evidence-aware labels, dependency previews and guarded coordinated physical-key moves. [Candidate Windows artifact](https://github.com/bencrow7-cpu/truekeys/actions/runs/51889408930/artifacts/17889376605) · [Source](https://github.com/bencrow7-cpu/truekeys/tree/6265bbd830c4b1aee538e73d678503e920127e8f) · [Action research](https://github.com/bencrow7-cpu/truekeys/blob/trukey-rc13-r54/docs/RC13-ACTION-RESEARCH.md). All 19 CI steps passed; gameplay acceptance pending. Baseline 15 remains stable.

[Current roadmap and limitations](docs/FINAL-RELEASE-REQUIREMENTS.md)

## Verification and source

The released R53 package passed all 19 CI steps and 10 owner-reported manual verification groups across VODKA, LMB and shared operation.

- [Exact released source](https://github.com/bencrow7-cpu/truekeys/tree/7a2e21683c176da3de4b0b5d64fc990f7e21cd1f) · [Baseline 15 branch](https://github.com/bencrow7-cpu/truekeys/tree/trukey-baseline-15)
- [Approved R53 mappings](https://github.com/bencrow7-cpu/truekeys/blob/7a2e21683c176da3de4b0b5d64fc990f7e21cd1f/config/truekeys-swingers-rc12.ini)
- [Baseline 15 record](docs/BASELINE-15.md) · [Original Windows build](https://github.com/bencrow7-cpu/truekeys/actions/runs/51870461832)
- SHA-256 of the official ZIP: `2889139e5ecf66892395139d38a44515c2c297b4795246fb42c4510c90232ce1`

The default branch hosts the current project documentation; use the linked frozen commit for the exact released source. Earlier releases and development records remain available.

## Known limitations

- Door kick: V while equipped with a firearm; LMB while unarmed or melee-equipped. Moving the latter to V remains deferred.
- Advanced conditional-layer editing and additional runner support are not part of the stable release.
- Unverified action behavior and FPS improvements are not claimed.

## Credits and license

Forked from [FiveNine/truekeys](https://github.com/FiveNine/truekeys). Thanks to the upstream contributors, including ClearW0lf for the editor foundation and Night6767 for research. The project remains distributed under [GNU GPL v3.0](LICENSE), subject to the [third-party notices](THIRD-PARTY.md). Historical upstream instructions are available [here](https://github.com/bencrow7-cpu/truekeys/blob/b42f7ef8089d47085adff2d06724d2e0ee63f8fc/README.md#historical-upstream-documentation); they do not describe the current fork's Windows installation procedure.

[Report issues](https://github.com/bencrow7-cpu/truekeys/issues) · [All releases](https://github.com/bencrow7-cpu/truekeys/releases)
