# Swingers Edition changelog

This records changes introduced by this fork, not upstream TrueKeys release notes. See [Baseline 17](BASELINE-17.md) and the [official 1.1 release](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.1.0) for current acceptance and downloads.

## v1.1.0 — Baseline 17 (December 26, 2026 Pacific)

- VODKA is the active development target; existing LMB and Both runner paths are retained as legacy.
- R54 Bindings overhaul: contextual descriptions and evidence-coded native IDs, dependency previews, safe coordinated whole-key moves with alias retargeting, preview and undo. Selective function moves across shared runtime-owned routes remain incomplete.
- 1.1 RC1–RC5: accepted unaimed firearm strike, household and scripted activity mappings, controller/KMB comparison and native TV power, direction prompts and view/exit improvements. RC5 approved as Baseline 16 with initial standing-TV LMB defect; skipped regressions not counted as new passes.
- RC6: native up/left menu navigation and controller navigation passed, alternate VODKA active profile recognition passed, editor save/save-and-close and failed-save protections passed. The standing-TV entry experiment failed and was removed; retain Baseline 16 gameplay mappings.
- Final optimized production build disables ordinary diagnostic logging, automatic capture and debug keys, including stale logging options. Configuration status and fatal errors remain. Owner approved Baseline 17 with known limitation; final binary passed CI, not independently gameplay-tested.
- Aimed firearm strikes and V door-kick remapping with melee equipped are removed objectives, not active bugs to fix. Standing TV LMB entry remains open only with new evidence.

## v1.0.0 — Baseline 15 (R53)

**Released December 25, 2026 (Pacific time).** The exact verified RC12 ZIP was promoted without recompilation or repackaging.

| Area | Fork changes included in the official release |
|---|---|
| Native gameplay | Context-aware light/heavy melee and combos; locked-on melee and defense; grapple and throwing routing; aiming/shoulder and fine-aim refinements; native keyboard/mouse, retaining accepted mappings |
| VISE | F4 toggle, overlay input isolation, Backspace submenu/root navigation, full gameplay input recovery |
| Windows installer | VODKA, Larpmorebetter (LMB), Both runners shared mode; prelaunch disk recognition, read-only checks, remembered paths, target-readiness invalidation and shared registration |
| Bindings & Settings | Learned contextual descriptions, search, references derived from current INI keys, save/runtime reload, preset/profile handling and pending-native-target safety |
| Maintenance | Explicit obsolete installation-backup cleanup, restoration of latest verified LMB settings, protected profiles and restoration point, partial-failure reporting; native runner ownership checks |
| Production | Suppressed unnecessary TrueKeYs diagnostic files during normal operation; optimized Windows CI; compact precompiled package and integrity/provenance files |
| Branding | Approved Swingers Edition neon logo and installer naming |
| Architecture | Modular runner adapters for current VODKA/LMB support; future integrations remain separate |

## Major accepted development milestones

- RC2/R43: F4 VISE toggle and input isolation; Baseline 7.
- RC3/R44: prelaunch installer recognition; RC4/R45: Backspace recovery, Baseline 8.
- RC5/R46: production logging suppression and editor reload, Baseline 9.
- RC6/R47: branding, Baseline 10; RC7/R48: approved angled neon logo and legacy backup cleanup, Baseline 11.
- RC8/R49: experimental melee-equipped V door kick did not pass the corrected retest and was **not promoted**.
- RC9/R50: contextual descriptions, search and remapped conditional-key reference, Baseline 12.
- RC10/R51: persisted runner/game target paths and pending-native target protections, Baseline 13.
- RC11/R52: shared backend and reduced distribution documentation, Baseline 14.
- RC12/R53: VODKA target invalidation, read-only checks and readiness, safe uninstall registration, final consolidated verification, Baseline 15.

## Historical post-release milestone — RC13 (R54)

Bindings Editor / Contextual Labeling Overhaul: human-readable functions and states; evidence-coded action labels; actual configured route/dependency preview; simplified safe coordinated remapping. The current development research reviewed 73 unnamed entries, recovering 38 external catalogue action-name matches plus two independently hash-derived candidate names (not verified gameplay behaviors), along with contextual evidence for six configured IDs. Unidentified actions remain identified by raw ID and are not silently moved. RC13 was built and its editor work carried forward into 1.1; see the current Baseline 17 record and roadmap.

## Known limitations

Standing TV LMB entry remains unresolved. The preferred V door-kick mapping with a melee weapon is no longer an objective; the accepted behavior is V with firearms, LMB with melee weapons or unarmed. Further runner support, unverified contextual actions, and advanced-layer editing are not claimed. No measured FPS gain is claimed.

Historical evidence is retained in the [prior roadmap](https://github.com/bencrow7-cpu/truekeys/blob/b42f7ef8089d47085adff2d06724d2e0ee63f8fc/docs/FINAL-RELEASE-REQUIREMENTS.md), baseline records, git history, and [previous releases](https://github.com/bencrow7-cpu/truekeys/releases). GPL and upstream credits remain intact.
