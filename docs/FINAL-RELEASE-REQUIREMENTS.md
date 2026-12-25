# TrueKeYs Swingers Edition — Final release requirements

**Status:** Approved requirements; Baseline 11 (RC7/R48) is the current accepted development baseline. Final release remains pending.  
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
- Retain the documented R42 non-blocking issue: one unidentified runner acknowledged the installation only after the game was launched. Both runners mode worked. Do not infer the affected runner or root cause; defer investigation to installer maintenance.
- R42 acceptance was 18 Pass / 1 Partial / 0 Fail / 0 Skip for installer/editor checks; gameplay validation was outside that scope. A successful CI build is not a gameplay verification.
- Build and verify a ready-to-use Windows x64 package with successful CI and a valid artifact, and perform focused final validation of branding, production logging suppression, installation, editor persistence and supported-runner compatibility before release.
- Present manual test groups using vertically stacked interactive Pass/Fail/Partial/Skip controls, notes, and a Submit test results button.

## 5. Implementation status
See [Baseline 11 acceptance and provenance](BASELINE-11.md) for the current verified source and artifact.

| Area | Current status |
|---|---|
| Installer/edition branding | Accepted in RC6 and RC7 (approved angled neon artwork); internal filenames and existing taskbar icon retained. |
| Unified VODKA/LMB/Both operation | Accepted in targeted manual checks; future runner modularization remains a requirement. |
| Prelaunch installation recognition | RC3/R44 corrected the reported R42 issue; verified in subsequent candidates, including R48. |
| VISE F4 and Backspace recovery | RC2 and RC4 corrections accepted; regression checks passed in R48. |
| Production diagnostic suppression | RC5/R46 manual checks passed; production CI and selected marker checks continue. No performance benchmark claimed. |
| Obsolete backup cleanup | RC7/R48 explicit verified cleanup and restoration passed; essential and unverified files retained. |
| Release validation | Optimized Windows RC7 build passed; 13 prior acceptance checks and 10 gameplay checks passed, with 2 Partial results for door-kick prompt/execution. RC8/R49 compiled but failed the survival-knife V door-kick target in both runners on the initial and corrected targeted retest (6 Pass / 2 Fail). No unrelated regressions reported. Keep R48 as the approved baseline; the V preference remains open pending verified door-specific context. See Baseline 11 gameplay record. Final release remains pending. |

This documentation update does not change the frozen source or regenerate the tested artifact.
