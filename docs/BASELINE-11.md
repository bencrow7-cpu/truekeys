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

Resume focused gameplay testing using the existing R48 package: unarmed light/heavy/combo attacks, locked-on melee (unarmed and weapon), block/dodge/counter under RMB, reflex-sight fine aim, and door kick. Earlier test results do not establish present failures. The current INI intentionally does not expose an unverified grapple-turn action. Record concrete results before proposing mapping changes.

Future runner adapter expansion remains a development requirement; no additional runner was introduced by RC7. Preserve all earlier frozen baselines and the exact tested artifact. Do not promote a new candidate without explicit owner approval and the required CI/manual gates.
