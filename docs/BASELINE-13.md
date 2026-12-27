# Baseline 13 — TrueKeYs Swingers Edition RC10 (R51)

> Historical baseline record; current approved release is [Baseline 17 / 1.1](BASELINE-17.md). Status statements below describe the original acceptance period.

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
## RC11 / R52 candidate — December 25, 2026

- [Candidate source](https://github.com/bencrow7-cpu/truekeys/tree/trukey-swingers-rc11), commit `6f4afc9434d3425dabbb614a3640ba40b3cea669`, parent frozen R51. Shared backend contract separates execution from preflight/runtime/helper order; no new runner or gameplay/INI mapping-body change. Lean distribution now contains exactly ten files with one consolidated user guide.
- [Optimized Windows run 51867162111](https://github.com/bencrow7-cpu/truekeys/actions/runs/51867162111) succeeded (19 steps); dependency-only cache hit/restored, first-party code rebuilt. Runtime 204 controls + 86 runtime passed in both development and production; layered editor 38, R50 adapter 3 and context 2, R51 target 3, new R52 backend 6 passed; all retained gates including frozen helper and exact package allowlist passed. Runtime release compile 35.60s, UI 54.61s, setup to artifact upload ~4m00s.
- [Artifact 17880003687](https://github.com/bencrow7-cpu/truekeys/actions/runs/51867162111/artifacts/17880003687), 11,789,753 bytes, SHA-256 `c2d437ab6b6fcb9f8effb511f35a6659b4773b2fd151f023d64d8e70c8640e20`. Independently verified ZIP, all nine internal file checksums, exact ten file set (26 in RC10), x64 PE headers, exact R52 INI and guide, CI provenance. Historical Markdown retained on GitHub. Manual testing completed below; owner promotion approval pending. Public test release remains R51.

### R52 consolidated manual acceptance — December 25, 2026

**Owner-reported results: 9 Pass / 0 Fail / 0 Partial / 0 Skip.** No additional notes. Testing uses the consolidated development standard; retained automated regression gates and previously accepted mappings supplement the focused manual matrix.

| Check | VODKA | LMB |
|---|---|---|
| Prelaunch recognition, read-only check and installation | Pass | Pass |
| Reversible bindings edit saves and confirms runtime reload | Pass | Pass |
| Normal gameplay mappings and F4/Backspace input recovery | Pass | Pass |

| Shared verification | Result |
|---|---|
| All three modes retain correct paths and settings after reopening | Pass |
| Disposable installation, cleanup and restoration; profiles and current restore point protected | Pass |
| Pending native binding changes prevent target switch without modifying saved paths | Pass |

R52 is eligible for promotion to Baseline 14, subject to explicit owner approval. No additional gameplay mapping changes, new runner support or final release readiness are claimed. R51 remains the accepted baseline and current public test release until promotion. Next milestone: consolidated RC12 release readiness, with a new optimized build only if substantive changes justify it.
