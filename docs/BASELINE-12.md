# Baseline 12 — TrueKeYs Swingers Edition RC9 (R50)

**Status:** Approved by the owner on 2026-12-25 following all 16 scheduled manual checks passing. Current accepted development baseline and updated public test release; not final release.

- Frozen source: [trukey-baseline-12](https://github.com/bencrow7-cpu/truekeys/tree/trukey-baseline-12); exact commit `9677fcc1c7655df0f37618004da505cd5ad90a31`.
- [RC9 candidate](https://github.com/bencrow7-cpu/truekeys/tree/trukey-swingers-rc9) / [optimized Windows build 51854901607](https://github.com/bencrow7-cpu/truekeys/actions/runs/51854901607), successful, 19 steps; dependency-only cache restored; runtime release compilation 27.27s, UI 40.86s, setup to upload ~3m31s.
- [Public test release 2](https://github.com/bencrow7-cpu/truekeys/releases/tag/baseline-12-r50-test.2), original artifact 17875672471; exact Windows ZIP 11,809,327 bytes, SHA-256 `a8839cc83da139db56bf2ec08847a319c9a6b3f4fb84f7dbc8bc9167178feae2`. [Publication verification run 51858432265](https://github.com/bencrow7-cpu/truekeys/actions/runs/51858432265) succeeded; source, original CI and uploaded ZIP verified. Previous R48 release remains available.
- All R48 regression gates and R50 adapter/context tests passed; package checksums, x64 binary and exact mapping-body verified. The original packaging metadata correctly reported that gameplay was unverified at CI time; the subsequent manual results below supersede that status.

| Test | VODKA | LMB |
|---|---|---|
| Installer recognizes installation before game launch | Pass | Pass |
| Bindings action descriptions and contextual search work | Pass | Pass |
| Conditional gameplay mappings display correctly for LMB, N and V | Pass | Pass |
| Bindings editor saves changes and confirms runtime reload | Pass | Pass |
| Normal gameplay and combat mappings remain unchanged | Pass | Pass |
| F4 and Backspace VISE navigation and recovery work | Pass | Pass |

| Shared verification | Result |
|---|---|
| Both runners mode recognizes installation and retains settings | Pass |
| Conditional mapping reference follows custom remapped keys | Pass |
| Installation, cleanup and restoration work on a disposable installation | Pass |
| Approved branding, profiles and current restoration point remain intact | Pass |

**16 Pass / 0 Fail / 0 Partial / 0 Skip.** No additional notes.

The R50 mapping body equals R48; no R49 trial code is present. V door kick with melee weapons remains deferred (V with firearm, LMB unarmed or melee-equipped). Runner adapter foundation and searchable contextual bindings/reference are accepted; no new runner or advanced-layer editor is claimed. [Prior baseline history](BASELINE-11.md) and [current roadmap](FINAL-RELEASE-REQUIREMENTS.md).
## RC10 / R51 candidate — 2026-12-25

- [Candidate source](https://github.com/bencrow7-cpu/truekeys/tree/trukey-swingers-rc10), exact commit `7ce37a76a28814fc6716413d42f245729e9508bc`, parent frozen R50. Installer target snapshots and verified registration centralized; pending native edits prevent cross-target VODKA mutations; read-only inspection remains. Existing runtime, editor, helpers and R50 mapping body unchanged. No new runner introduced.
- [Optimized Windows build 51858996493](https://github.com/bencrow7-cpu/truekeys/actions/runs/51858996493) succeeded (19 steps); dependency-only cache hit/restored, first-party source freshly compiled. Runtime controls 204 + runtime 86 each development and production; layered editor 38, R50 adapter 3, context 2, new R51 target 3 passed, prior regressions and package gates passed. Runtime compile 35.87s, UI compile 52.52s, setup to artifact upload ~3m58s. No performance gain claimed.
- [Windows artifact 17877665534](https://github.com/bencrow7-cpu/truekeys/actions/runs/51858996493/artifacts/17877665534), 11,815,687 bytes, SHA-256 `ebaebe9e140947dbf4cf2d7ddd505eff6de8ac56e07f868e55d3d63577e22ac4`. Downloaded ZIP, internal manifest, Windows x64 PE, single exact R51 INI and provenance verified.
- Manual test results pending; public pre-release and accepted Baseline 12 remain R50.
