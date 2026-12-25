# Baseline 13 — TrueKeYs Swingers Edition RC10 (R51)

**Status:** Approved by the owner after the corrected manual acceptance: 14 Pass / 0 Fail / 0 Partial / 0 Skip. Current approved baseline and public test pre-release (not final release).

- [Frozen baseline](https://github.com/bencrow7-cpu/truekeys/tree/trukey-baseline-13), exact commit `7ce37a76a28814fc6716413d42f245729e9508bc`.
- [Candidate](https://github.com/bencrow7-cpu/truekeys/tree/trukey-swingers-rc10); [optimized Windows run 51858996493](https://github.com/bencrow7-cpu/truekeys/actions/runs/51858996493) succeeded (19 steps, dependency-only cache restored, runtime compile 35.87s, UI compile 52.52s, setup to upload ~3m58s).
- [Public test release 3](https://github.com/bencrow7-cpu/truekeys/releases/tag/baseline-13-r51-test.3); artifact 17877665534, 11,815,687 bytes, SHA-256 `ebaebe9e140947dbf4cf2d7ddd505eff6de8ac56e07f868e55d3d63577e22ac4`. [Publication workflow 51866659732](https://github.com/bencrow7-cpu/truekeys/actions/runs/51866659732) succeeded; exact uploaded ZIP and tag verified. Older public releases retained.
- R50 mapping body unchanged; target snapshots and pending-safe verified registration accepted. No independent third runner introduced.

| Test | VODKA | LMB |
|---|---|---|
| Recognition before game launch | Pass | Pass |
| Runner/game paths persist after reopening | Pass | Pass |
| Read-only check and installation | Pass | Pass |
| Contextual bindings save and runtime reload | Pass | Pass |
| Gameplay and F4/Backspace recovery | Pass | Pass |

| Corrected Both runners verification | Result |
|---|---|
| Switching VODKA/Larpmorebetter/Both retains paths and settings | Pass |
| Installation, cleanup and restoration on disposable installation | Pass |
| Profiles and current restoration point intact | Pass |
| Pending native edits prevent cross-target mutation without altering saved paths | Pass |

The initial four shared Fail results reflected an expectation of a third independent runner, not observed faults. The corrected retest supersedes them; the ten individual passes stand. No additional notes. All scheduled tests passed. Historical record: [Baseline 12](BASELINE-12.md).

RC11 development: streamline distribution to one guide and essential files; continue modular runner backend contract and retain all R51 gates and controls. V door kick with melee equipment remains deferred.
