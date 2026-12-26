# TrueKeYs Swingers Edition — Final release requirements

**Status:** Official release v1.0.0 published; Baseline 15 (RC12/R53) is the accepted baseline. Post-release Bindings overhaul begins separately.  
**Development reference:** Baseline 6 (R42), `325761cdd30ee64aa9f79657d7be3f8b289e801d`.  
**Scope:** Requirements and implementation status. Preserve every frozen baseline.

## 1. Official release branding
- Use the exact approved name **TrueKeYs Swingers Edition**, including capitalization.
- Apply it consistently to user-visible installer branding, window titles, documentation and final distribution package naming.
- Retain internal executable/DLL/config names, identifiers and paths wherever compatibility, existing installs or runner discovery depend on them. Do not rename those solely for cosmetic consistency.
- Apply branding only during final release preparation; existing candidate and baseline identities remain intact.

## 2. Unified operation and future runner support
- Preserve the shared Windows installer, runtime, editor and confirmed mapping system for VODKA and LMB, including Both runners mode.
- Leave the project open to future runner integrations without requiring an architectural rewrite or duplicating the shared runtime, editor or mappings.
- Isolate runner-specific discovery, preflight, paths, loader/ownership behavior and installation/restore logic behind modular adapter boundaries; retain shared settings and selection persistence.
- A new runner must support safe detection and validation, correct shared game path registration, correct installation and restore behavior, conflict prevention (no duplicate input-mapper ownership), access to shared Bindings/Settings, and non-destructive persistence.
- Use a reusable targeted compatibility test template: new-runner install/check/restore, editor access and persistence, shared input ownership and a small relevant regression set for existing runners. Reuse CI/unit tests and disposable fixtures where possible. Avoid unrelated full-project manual retesting when the change is isolated.
- If shared runtime, mapping logic, ownership or common installer/editor code changes, expand regression testing to the affected existing runners. Minimal testing means focused risk-based testing, not skipping critical checks.

## 3. Production performance and logging
- Remove or disable all unnecessary Trukey-generated diagnostic logging in the final production build: runtime, input-event/debug, runner integration, installer and editor logs.
- Do not create unused or empty diagnostic log files; eliminate logging-related background tasks, avoid unnecessary formatting/I/O and disk writes, and minimize logging-related CPU overhead.
- Keep diagnostics available only in separate development/test builds. Production builds must not generate diagnostic logs during normal operation.
- Preserve essential settings, profiles, migration/backup receipts, restoration metadata and on-screen error/status feedback. These are functional assets, not disposable diagnostic logs.
- Do not modify or suppress logs created independently by VODKA, LMB or other software as part of this requirement.
- Verify production behavior in both runners and shared mode: no Trukey diagnostic log files or unnecessary logging work, successful install/restore, retained settings and editor functionality.

## 4. Baseline protection and release acceptance
- Keep Baseline 6 (R42) and all earlier baseline refs intact; perform future changes on distinct candidate/release branches.
- Preserve R41 layered editor improvements, Baseline 5 (R40) migration/preflight and backup behavior, the R35 mapping body and all approved control mappings.
- Preserve unified installer, shared path registration, remembered runner mode/paths and shared editor access/persistence.
- Preserve historical R42 issue documentation: one unidentified runner acknowledged installation only after launching the game. Both runners mode worked. RC3/R44 prelaunch recognition corrected the reported behavior and both runners passed later acceptance; do not infer the historical runner or root cause.
- R42 acceptance was 18 Pass / 1 Partial / 0 Fail / 0 Skip for installer/editor checks; gameplay validation was outside that scope. A successful CI build is not a gameplay verification.
- Build and verify a ready-to-use Windows x64 package with successful CI and a valid artifact, and perform focused final validation of branding, production logging suppression, installation, editor persistence and supported-runner compatibility before release.
- Present manual test groups using vertically stacked interactive Pass/Fail/Partial/Skip controls, notes, and a Submit test results button.

## 5. Project goals and completion — December 25, 2026

**Official stable release:** [v1.0.0 / Baseline 15 (R53)](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.0.0), exact verified package, no rebuild.  
**Previous public test release:** [Baseline 14 / RC11 (R52)](https://github.com/bencrow7-cpu/truekeys/releases/tag/baseline-14-r52-test.4), published as a pre-release; R48, R50 and R51 releases remain available.  
**Latest development:** [RC12 / R53](https://github.com/bencrow7-cpu/truekeys/tree/trukey-swingers-rc12) — consolidated source complete, local preflight 11/11 passed, optimized Windows build and all 19 CI steps passed; package verified; consolidated manual acceptance 10/10 passed. R53 promoted to Baseline 15 and published.
**Accepted baseline:** R53. [Full acceptance and provenance](BASELINE-15.md).

**Milestone completion: 12 of 13 (92%) complete/accepted for their stated scope; 1 expressly deferred.** This is an equally weighted milestone count, not an estimate of engineering effort, ETA, complete control coverage, or final release readiness.

| # | Goal | Completion level | Current evidence / next step |
|---|---|---|---|
| 1 | Preserve and validate native keyboard/mouse gameplay controls | Complete for baseline scope | R48 verified light/heavy combos, locked-on melee and defense, reflex-sight fine aim; door-kick preference separately tracked below. |
| 2 | Unified VODKA/LMB/Both installer, settings and shared mapping/editor | Accepted | R42 onward; existing mode selection, shared paths, persistence and restore verified. |
| 3 | Recognize installations before game launch | Accepted | RC3/R44 corrected the reported R42 issue; verified through R48. |
| 4 | F4 VISE overlay, submenu Backspace and gameplay input recovery | Accepted | RC2/R43 and RC4/R45; verified on both runners. |
| 5 | Production diagnostic suppression | Accepted | RC5/R46 gameplay checks passed; production gates retained. No measured FPS gain claimed. |
| 6 | TrueKeYs Swingers Edition branding | Accepted | RC6/R47 and RC7/R48; approved angled neon artwork and user-visible naming. Internal compatibility names and existing taskbar icon retained. |
| 7 | Obsolete backup cleanup and safe restoration | Accepted | RC7/R48 cleanup and disposable-install restoration passed; current restoration point, essential and unverified files protected. |
| 8 | Verified optimized Windows x64 build pipeline | Complete | Successful R48 and R50 CI; dependency-only caching, retained regression gates, checked ZIP contents and exact INI. |
| 9 | Initial public test release | Complete | Verified R48, R50, R51 and R52 ZIPs and checksums published on GitHub Releases; exact frozen baseline tags. |
| 10 | Modular runner support / future runner integration | Accepted for current supported runners | R50 typed adapters, R51 target safety, R52 shared backend and R53 VODKA boundary/readiness passed automated and owner checks. Current two-runner scope is verified; additional runner integrations remain future extensions. |
| 11 | Context-rich binding descriptions and remapping assistance | Accepted | RC9/R50 searchable action explanations, INI-derived conditional key references and custom remaps passed manual verification. Accepted as Baseline 12; advanced-layer editing is not implemented. |
| 12 | Preferred V door-kick with melee weapon, without combat conflicts | Deferred | RC8/R49 failed the survival-knife target in both runners. Retain R53's unchanged R48 behavior: V with firearm, LMB unarmed/melee-equipped, until a door-specific context is confirmed. |
| 13 | Final release validation and promotion | Complete | R53 CI 19/19, exact artifact verified and consolidated manual tests 10/10 passed. Owner approved Baseline 15 and official v1.0.0; publication-only verification passed. |

### Historical candidate testing priorities (completed or deferred; retained for provenance)

1. RC9: all 16 scheduled owner checks passed, including runner installation, shared mode, context/search and custom-key reference, save/reload, F4/Backspace, unchanged gameplay and disposable-installation restoration. Owner approved as Baseline 12.
2. RC10 was approved as Baseline 13 following the corrected 14/14 acceptance. RC11 starts from R51, separates runner backend execution/sequence and will streamline the Windows package to one consolidated guide plus required runtime, license, checksum and provenance files. Keep all historical Markdown on GitHub. Existing modes are VODKA, Larpmorebetter and Both runners; the latter is not an additional runner. Confirm a named third runner and its compatibility requirements before integration.
3. Revisit door-specific native context only with sufficient evidence. Other historically unverified contextual actions (such as a dedicated grapple-turn mapping) should be tested separately before claiming completion; no additional key changes are implied by this roadmap.
4. Finish focused final acceptance, user documentation, compatibility scope and release approval.

### Release and test evidence

- R48: 13/13 scheduled acceptance checks passed; subsequent gameplay 10 Pass / 2 Partial (door-kick preference). Combined 23 Pass / 2 Partial; R48 was the prior accepted baseline.
- R49: 6 Pass / 2 Fail in the authoritative corrected door-kick retest. Not promoted.
- R50: optimized Windows build and automated tests passed; owner manual testing 16 Pass / 0 Fail / 0 Partial / 0 Skip. Owner approved Baseline 12; exact public test release 2 published. [Candidate build](https://github.com/bencrow7-cpu/truekeys/actions/runs/51854901607).
- R48 initial test release: exact precompiled ZIP from run 51755799778, verified SHA-256 `de2e6d38bb65b3c7a4ede6511c9e630cec942e8ba3a48340bbad5eadcae9e92d`. [Publication verification workflow](https://github.com/bencrow7-cpu/truekeys/actions/runs/51856647811). No gameplay or installer source changed to publish it.

This status page is maintained on the default branch; frozen baseline source and release asset remain unchanged.

- RC10/R51: [optimized Windows CI passed](https://github.com/bencrow7-cpu/truekeys/actions/runs/51858996493); exact R50 mapping body and automated target tests passed; 10 individual-runner checks passed; the owner clarified the initial four shared failures reflected a third-runner expectation. Corrected shared retest 4 Pass / 0 Fail; authoritative combined results 14 Pass / 0 Fail / 0 Partial / 0 Skip. R51 approved as Baseline 13 and exact public test release 3 published. See [Baseline 12 candidate record](BASELINE-12.md).

- R52: [optimized Windows CI passed](https://github.com/bencrow7-cpu/truekeys/actions/runs/51867162111); all retained tests and six new backend tests passed. One user guide, exact ten-file ZIP independently verified. Owner consolidated manual testing 9 Pass / 0 Fail / 0 Partial / 0 Skip; owner approved Baseline 14 and exact public test release 4 published. See [Baseline 13 candidate record](BASELINE-13.md).

## 6. Consolidated release-readiness milestone (historical plan)

**Decision gate:** R52 consolidated manual testing passed 9/9; owner approved Baseline 14 and public test release 4 published without duplicate build. R52’s package, mapping identity and automated backend tests have already been verified. Manual testing verified real runner installation, editor/input recovery and shared target/restore behavior.

For RC12, batch evidence-backed remaining work into a single proposed RC12 (R53) release-readiness milestone rather than incremental candidates:

- Review and complete the existing VODKA/LMB adapter boundaries for discovery, ownership checks, preflight and install/restore execution, retaining shared target registration and Both runners behavior. Fix only demonstrated gaps and add automated regression/negative-path coverage before compiling.
- Review historically unverified contextual actions against current evidence. Do not change approved mappings speculatively; document unsupported or deferred behavior. The melee-equipped V door-kick preference remains deferred unless reliable door-specific context is established and the owner agrees to revisit it.
- Complete compatibility documentation, consolidated user guide and release packaging/provenance; preserve established branding, exact accepted bindings, production logging suppression, profiles and restoration safety.
- Run retained and new targeted tests before one optimized Windows build, then one consolidated acceptance matrix covering affected paths and final release gates. If review shows no material code change is needed, reuse the already verified accepted package rather than compiling for documentation or metadata alone.
- No additional runner is implied by Both runners mode. A real additional runner requires a named compatible target, verified discovery/ownership/install requirements and targeted acceptance; otherwise future integration remains an extension capability, not a claimed supported runner. Obtain owner disposition before final release.
- Keep frozen baselines and existing public releases unchanged. Record acceptance evidence, obtain explicit owner approval before promotion, and use a separate candidate branch for any new public source/build, subject to authorization.

- [Baseline 14 publication](https://github.com/bencrow7-cpu/truekeys/actions/runs/51869058615) succeeded; owner approved R52 and authorized one substantive public RC12 build. Exact source and ZIP frozen; R51 and earlier releases retained.


## 7. Post-release add-on — Bindings editor and contextual labeling overhaul

**Owner-requested follow-on milestone; authorized to start after official release.** Not part of R53 or the initial official release. Baseline 15 is frozen and the add-on is separate development; consolidate scope under the development standard.

- Overhaul the Bindings screen layout and all user-facing action, state, group and control labels for straightforward keyboard/mouse remapping. Use plain-language names and concise descriptions; preserve raw native identifiers as searchable technical references, not the primary presentation.
- Present each mapping's applicable contexts and conditions from the actual loaded INI: player state, aiming/lock-on, weapon type, carried objects, vehicle, interaction/menus/VISE, modifiers, tap versus hold and overrides where supported by verified configuration. Make context-dependent shared keys distinguishable from real conflicts.
- Provide searchable labels, native identifiers, assigned keys, contextual synonyms and categories; make related actions easy to find without requiring knowledge of native identifiers. Show actual current keys, not hard-coded defaults; reflect custom remaps and disabled/blocked actions accurately.
- Make remapping clearer: show old/new key and affected contexts, detect duplicates or contradictory assignments according to existing native-only/one-function-one-key rules, distinguish independent state-specific bindings from linked conditional routes, and offer safe undo/revert and explicit confirmation for changes that affect multiple contexts. Preserve current save/reload behavior, profiles, settings, pending-native-target protections, shared runner support and F4/Backspace functionality.
- Audit all supported mappings against accepted configuration, prior gameplay findings and available native evidence; label uncertain/unverified conditions as such rather than inventing action behavior. In particular preserve the accepted firearm V vs unarmed/melee LMB door-kick behavior; deferred changes are not implicitly authorized. Any advanced-layer editing beyond the currently read-only context reference requires validated parsing, round-trip preservation and dedicated regression tests.
- Use an original interface matching the existing TrueKeYs Swingers Edition branding without altering approved gameplay defaults or changing the runtime merely for display improvements. Keep legacy INI compatibility and preserve unknown entries, comments and user customizations.
- Acceptance: automated stock/custom INI fixtures, label coverage and search tests, context-aware conflict/round-trip tests, reversible edits and save/runtime reload; one focused interactive user matrix across supported runners. No additional optimized builds solely for minor wording/cosmetic tweaks.

The original 13-milestone completion metric excludes this separate post-release enhancement. Track its own scope and progress after initial final release approval.

### RC12 development checkpoint

Candidate `6ca3d04b282a56fb0a74fae3f2898c3623097271` is published on [the separate RC12 branch](https://github.com/bencrow7-cpu/truekeys/tree/trukey-swingers-rc12); optimized ref matches. VODKA typed operation/preflight and target safety, persistent stop feedback and shared partial-failure reporting are implemented; local Python checks 11/11 passed. All retained Windows gates and five new Rust tests are configured. GitHub Actions was disabled for the fork at initial publication. Owner authorized re-enabling Actions; identical source tree re-triggered on commit `7a2e21683c176da3de4b0b5d64fc990f7e21cd1f`. No duplicate build. At this historical checkpoint the post-release Bindings overhaul was queued.

### RC12 optimized build — December 25, 2026 (Pacific time)

- [Optimized Windows run 51870461832](https://github.com/bencrow7-cpu/truekeys/actions/runs/51870461832) completed successfully: 19/19 steps, warm dependency-cache hit and restore, runtime release compile 38.90 s, installer release compile 55.52 s, setup to artifact upload ~4m06s. Single RC12 run after re-enabling Actions.
- Exact build commit `7a2e21683c176da3de4b0b5d64fc990f7e21cd1f` on RC12 and optimized refs; identical tree to initial candidate `6ca3d04b282a56fb0a74fae3f2898c3623097271`. All retained runtime, editor, installer, profile and frozen helper gates passed; five new R53 tests passed, 204 control and 86 runtime tests passed in both dev and production.
- [RC12 artifact 17881712710](https://github.com/bencrow7-cpu/truekeys/actions/runs/51870461832/artifacts/17881712710), 11,792,653 bytes, SHA-256 `2889139e5ecf66892395139d38a44515c2c297b4795246fb42c4510c90232ce1`. Independently verified exact ten-file ZIP, nine internal checksums, x64 PE headers, R53 guide and INI (Windows CRLF), byte-identical R52 mapping body, and matching provenance. Manual acceptance 10/10 passed; subsequently approved as Baseline 15.


### RC12 consolidated release-readiness acceptance — December 25, 2026 (Pacific time)

**Owner-reported results: 10 Pass / 0 Fail / 0 Partial / 0 Skip.** No additional notes. All scheduled real-environment release-readiness checks passed.

| VODKA | Result |
|---|---|
| Installation recognized prelaunch; read-only check and installation | Pass |
| Changed game/executable paths invalidate previous readiness; correct target recheck restores it | Pass |
| Disposable uninstall does not unexpectedly change registered editor target | Pass |
| Normal gameplay, Bindings save/reload and F4/Backspace recovery | Pass |

| LMB | Result |
|---|---|
| Installation recognized prelaunch; read-only check and installation | Pass |
| Disposable installation, cleanup and restoration | Pass |
| Normal gameplay, Bindings save/reload and F4/Backspace recovery | Pass |

| Shared verification | Result |
|---|---|
| VODKA, LMB and Both preserve paths, profiles and shared settings | Pass |
| Pending native edits prevent cross-target operations without changing saved paths | Pass |
| Approved branding and no new Trukey diagnostic logs in normal gameplay | Pass |

R53 was eligible for owner approval as Baseline 15 and first final release, limited to existing VODKA and LMB operation (Both is a shared configuration). The modular adapter boundary and release-readiness verification are complete for that scope; no independent future runner is claimed. The owner has previously deferred the V melee door-kick preference; preserve accepted V firearm/LMB melee and unarmed behavior. Owner explicitly approved publication and retention of documented deferred limitations. Published original verified R53 bytes with embedded RC12 provenance, without recompilation. Baseline 14 and previous public releases remain unchanged.

### Official release and Baseline 15 approval — December 25, 2026 (Pacific time)

Owner approved RC12 as Baseline 15, authorized official publication of the exact verified package without a rebuild, retained deferred limitations and authorized post-release Bindings overhaul development. [Official stable v1.0.0](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.0.0) published successfully via [publication-only run 51883340717](https://github.com/bencrow7-cpu/truekeys/actions/runs/51883340717). GitHub's asset digest matches the verified original R53 ZIP. Frozen source and complete evidence: [Baseline 15](BASELINE-15.md). Future runner integrations and the preferred V melee door kick remain deferred. No new public candidate or optimized build has been initiated for the add-on.
