# Baseline 11 — TrueKeYs Swingers Edition RC7 (R48)

**Status:** Approved by the project owner after 13/13 scheduled manual checks passed; stable development baseline, not a final release.

## Source and package

| Item | Value |
|---|---|
| Frozen source | [trukey-baseline-11](https://github.com/bencrow7-cpu/truekeys/tree/trukey-baseline-11) |
| Exact tested commit | `11d30378e6b80e31782ec754ff133c2f627b27d4` |
| Candidate branch | [trukey-swingers-rc7](https://github.com/bencrow7-cpu/truekeys/tree/trukey-swingers-rc7) |
| Optimized build | [51755799778](https://github.com/bencrow7-cpu/truekeys/actions/runs/51755799778) — passed |
| Precompiled package | [TrueKeYs-Swingers-Edition-RC7-Windows-x64.zip](https://github.com/bencrow7-cpu/truekeys/actions/runs/51755799778/artifacts/17835784184) |
| Artifact ID | 17835784184 |
| ZIP size | 11,795,426 bytes |
| ZIP SHA-256 | `de2e6d38bb65b3c7a4ede6511c9e630cec942e8ba3a48340bbad5eadcae9e92d` |
| GitHub artifact expiry | January 24, 2027 (subject to retention) |
| Approved configuration | [R48 candidate INI](../config/truekeys-swingers-rc7.ini) |

The downloaded artifact passed ZIP integrity, internal SHA-256 checks, Windows binary checks,
exact embedded angled-logo check, mapping comparison (normalizing Windows line endings),
selected production diagnostic-marker checks, and build-provenance validation.

## Manual acceptance

| Check | VODKA | LMB |
|---|---|---|
| Approved angled neon logo displays correctly | Pass | Pass |
| Installation recognized before game launch | Pass | Pass |
| Bindings and Settings function correctly | Pass | Pass |
| Gameplay mappings and F4/Backspace recovery unchanged | Pass | Pass |

| Shared verification | Result |
|---|---|
| Outdated backup and migration warnings removed | Pass |
| Both runners mode functions correctly | Pass |
| Obsolete installation backup cleanup works | Pass |
| Current restoration point and existing profiles intact | Pass |
| Restoration works after cleanup on a disposable installation | Pass |

**Total: 13 Pass / 0 Fail / 0 Partial / 0 Skip.** No additional notes were reported.

## Accepted behavior and scope

- The approved angled cyan/pink neon logo displays in the installer. The Windows taskbar icon is unchanged.
- The exact R48 mapping body is preserved from Baseline 10. F4 opens/closes VISE; Backspace navigates submenus and exits the root with gameplay input recovery.
- Shared VODKA/LMB installation, prelaunch disk recognition, editor, profile persistence and restoration remain supported.
- Backup cleanup is explicit and permanent for qualifying superseded snapshots. The latest verified restoration point, native archives, unknown or unverified data and unrelated files remain protected. See the [cleanup guide](SWINGERS-RC7.md).
- Production diagnostic suppression carries forward RC5; functional status and restoration metadata remain. No measured FPS gain is claimed.

## Remaining validation

### R48 gameplay regression — owner-reported results

| Check | VODKA | LMB |
|---|---|---|
| Unarmed light (LMB), heavy (N) and alternating combos | Pass | Pass |
| Locked-on unarmed attacks while holding RMB | Pass | Pass |
| Locked-on light and heavy melee weapon attacks | Pass | Pass |
| Space block, dodge and counter while holding RMB | Pass | Pass |
| Reflex-sight pistol fine aim using N while aiming | Pass | Pass |
| Door kick prompt and execution using LMB | Partial | Partial |

**Gameplay: 10 Pass / 0 Fail / 2 Partial / 0 Skip. Combined with the 13 earlier acceptance checks: 23 Pass / 0 Fail / 2 Partial / 0 Skip.**

Owner observation: door kick prompt shows V with a firearm equipped, and LMB with a melee weapon equipped or unarmed. The owner prefers V for door kicking while a melee weapon is equipped, if this does not introduce conflicts. No failure mode beyond the reported inconsistency is inferred.

### RC8 (R49) candidate scope (owner approved, compiled experimental trial)

Investigate native door-context detection and prompt/action agreement. Prefer V for a confirmed door-kick context with a melee weapon, retaining existing mappings and behavior elsewhere, particularly melee attacks, grappling, melee-weapon throwing, firearm strikes and aimed throw cancellation. Do not bind V globally to an attack or introduce duplicate keys; retain the native-action and one-function/one-key rules. Confirm the actual action and the visible prompt in both runners, including firearm, melee-equipped and unarmed contexts; test normal combat and context exit for conflicts. If reliable context isolation is unavailable, stop and report rather than changing stable bindings.

**Owner direction:** include door-kick work in the next planned development build and its normal test cycle rather than requiring a standalone diagnostic candidate. Keep any additional diagnostic instrumentation restricted to development/testing; optimized production logging suppression remains required. The known ATTACK/SHOVE hints are shared with combat and the armed-weapon guard must not be removed solely on that evidence. A narrow SHOVE-only trial was implemented and compiled in RC8. It did not correct the reported survival-knife door kick; see the results below.

Earlier test results do not establish present failures. The current INI intentionally does not expose an unverified grapple-turn action. Baseline 11 remains frozen; the observation does not constitute a candidate fix or baseline promotion.

Future runner adapter expansion remains a development requirement; no additional runner was introduced by RC7. Preserve all earlier frozen baselines and the exact tested artifact. Do not promote a new candidate without explicit owner approval and the required CI/manual gates.

### RC8 build record — testing candidate, not a baseline

- [Candidate source](https://github.com/bencrow7-cpu/truekeys/tree/trukey-swingers-rc8), exact commit `b64015bbc20cd5ff2b534a69da8a4eac70acf2bf`.
- [Optimized Windows workflow](https://github.com/bencrow7-cpu/truekeys/actions/runs/51840187421) succeeded, using the rolling build ref and a warm dependency cache (restore logged successful).
- [Windows x64 ZIP](https://github.com/bencrow7-cpu/truekeys/actions/runs/51840187421/artifacts/17869747595), 11,801,542 bytes, SHA-256 `ceb52c016cf175ed93165b84b29a5bd2c5070bc43abbfe6fd1e6e2f0863b5caa`; artifact expiry January 24, 2027.
- CI: 205 controls + 87 runtime tests in each featured configuration, all installer and patcher, editor, registration, candidate replacement, runner compatibility, production marker and frozen helper checks passed. ZIP verified against GitHub digest, internal manifest (23 files), exact R49 INI (line endings normalized), executable signatures, approved embedded logo and provenance.
- Approximate stage durations from CI log boundaries: dependency cache restore 26s, runtime tests 29s, runtime and icon compile 38s, editor tests 21s, candidate UI tests 9s, installer compile 52s, packaging 10s, package verification 6s; checkout to upload ~3m40s. No isolated cache performance claim is made.
- The SHOVE-only trial is deliberately not a confirmed door identifier. Generic ATTACK, stale or conflicting hints, aiming, carry and unknown hands do not enable it. An NPC SHOVE prompt may still match; manually test both runners and reject any suppression/conflict. Gameplay results are recorded below; Baseline 11 stays frozen.


### RC8 (R49) manual gameplay — owner-reported results

| Test | VODKA | LMB |
|---|---|---|
| Firearm equipped: V prompt and door kick | Pass | Pass |
| Melee weapon equipped: V prompt and door kick | Fail | Fail |
| Unarmed: LMB prompt and door kick | Pass | Pass |
| Normal unarmed/armed LMB/N attacks and combos | Pass | Pass |
| Locked-on melee, block and dodge | Pass | Pass |
| V grapple, melee-weapon throw and firearm strike outside door context | Pass | Pass |
| NPC interactions and leaving door context without unintended attacks/stuck inputs | Pass | Pass |
| F4/Backspace VISE recovery | Pass | Pass |

**14 Pass / 2 Fail / 0 Partial / 0 Skip.** Owner tested the survival knife: the door prompt displayed LMB and the kick executed with LMB in both runners. The intended V remap failed; no regressions were reported in the remaining tested cases. The result does not establish which native prompt token was active or whether the experimental layer became eligible.

**Disposition:** RC8 remains an unsuccessful experimental candidate; Baseline 11 (R48) stays approved. Recommend excluding the unverified SHOVE-only layer from the next unrelated development candidate, preserving the working LMB door action until a door-specific native context can be verified. Do not broaden the shared ATTACK/SHOVE gate solely to force V.

### RC8 (R49) corrected targeted retest

The owner requested a retest after a possible testing error. The corrected submission is authoritative for the four retested checks per runner.

| Test | VODKA | LMB |
|---|---|---|
| Firearm equipped: V door kick | Pass | Pass |
| Survival knife equipped: V door-kick prompt and execution | Fail | Fail |
| Unarmed: LMB door kick | Pass | Pass |
| Normal combat and V interactions remain unaffected | Pass | Pass |

**6 Pass / 2 Fail / 0 Partial / 0 Skip.** No additional notes. The corrected retest independently confirms the target V mapping remains unsuccessful in both runners; prior broader regression passes remain recorded separately, not double-counted. RC8 is not approved for baseline promotion. Preserve the working R48 mappings and do not carry the failed experimental route into unrelated development.

## RC9 / R50 candidate — 2026-12-25

- Baseline 11 remains R48. RC8's failed survival-knife V door-kick trial is deferred; the R50 control body matches R48 exactly.
- RC9 adds a typed runner adapter foundation (VODKA/LMB/Both unchanged) and searchable action notes plus an INI-derived read-only conditional mapping reference in the Bindings UI. No new runner or runtime mapping changes.
- Candidate: [trukey-swingers-rc9](https://github.com/bencrow7-cpu/truekeys/tree/trukey-swingers-rc9), commit `9677fcc1c7655df0f37618004da505cd5ad90a31`. Build: [optimized Windows run 51854901607](https://github.com/bencrow7-cpu/truekeys/actions/runs/51854901607), success, 19 steps. Dependency cache hit and restored; workspace source rebuilt. Runtime 204 controls + 86 runtime tests in each mode; editor 38, new adapter 3 and binding-context 2 passed, all other retained gates passed. Runtime release compilation 27.27s; UI release compilation 40.86s; run setup to artifact upload approx. 3m31s.
- Artifact [17875672471](https://github.com/bencrow7-cpu/truekeys/actions/runs/51854901607/artifacts/17875672471), 11,809,327 bytes; SHA-256 `a8839cc83da139db56bf2ec08847a319c9a6b3f4fb84f7dbc8bc9167178feae2`. Downloaded ZIP integrity, internal manifest checksums, x64 PE files, exact R50 INI and provenance verified. Manual gameplay and UI checks subsequently passed (see record below); not promoted.

## Initial public test pre-release — December 25, 2026

The owner authorized the first GitHub test release while RC9 is being evaluated. [Published baseline-11-r48-test.1](https://github.com/bencrow7-cpu/truekeys/releases/tag/baseline-11-r48-test.1) is a non-draft pre-release, not a final release or candidate promotion. Its tag resolves to the frozen R48 commit `11d30378e6b80e31782ec754ff133c2f627b27d4`.

The attached [Windows x64 ZIP](https://github.com/bencrow7-cpu/truekeys/releases/download/baseline-11-r48-test.1/TrueKeYs-Swingers-Edition-RC7-Windows-x64.zip) is byte-identical to the previously tested artifact (11,795,426 bytes; SHA-256 `de2e6d38bb65b3c7a4ede6511c9e630cec942e8ba3a48340bbad5eadcae9e92d`). No redundant rebuild was run. The [release publication workflow](https://github.com/bencrow7-cpu/truekeys/actions/runs/51856647811) succeeded, validating original CI success, source tag, ZIP integrity and uploaded asset digest before publication. R49 and R50 remain separate candidates; Baseline 11 is unchanged. See the [current project milestones](FINAL-RELEASE-REQUIREMENTS.md).

## RC9 (R50) manual acceptance — owner-reported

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

**16 Pass / 0 Fail / 0 Partial / 0 Skip.** No additional notes. All scheduled RC9 checks passed; the R50 candidate is subsequently approved by the owner as [Baseline 12](BASELINE-12.md). The V door-kick preference remains deferred; RC9 did not include the R49 experiment. The runner adapter foundation and read-only contextual binding reference passed manual verification, but future runner integrations and advanced-layer editing are not implied. The original public test pre-release still points to R48; the latest public test update is R50.
