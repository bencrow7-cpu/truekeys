# TrueKeYs Swingers Edition RC11 (R52)

Start from approved Baseline 13 / RC10 R51 (7ce37a76a28814fc6716413d42f245729e9508bc). Exact mapping body unchanged; no gameplay/runtime, editor, assets, helper, mode ID or registration changes.

## Shared runner backend boundary
The shared installer now uses a backend contract for helper execution and runtime setup. The common sequence preserves read-only preflight -> runtime installation -> runner mutation; failed preflight or runtime install stops before runner mutation. Check, restore and cleanup never invoke runtime installation. Existing bundled Windows helper arguments, output reports, core call, registration rules and VODKA preflight are unchanged. Six new mock-backed tests exercise order, short-circuiting, error/report preservation and unsuccessful helper results without editing real installations. This facilitates future adapter implementation; no independent third runner is introduced.

## Lean package
The exact package file set is enforced: truekeys.exe, truekeys.dll, lmb-helper.exe, truekeys.ini, input_icons_truekeys.gfx, USER-GUIDE.md, LICENSE.txt, THIRD-PARTY.txt, SHA256SUMS.txt, BUILD-PROVENANCE.txt. Historical candidate/baseline/roadmap Markdown remains in GitHub only. Existing optimized build, tests, per-file checksums and frozen-helper fixture checks remain intact.

## Acceptance
Verify individual VODKA and LMB recognition, Check, install, profiles/bindings and gameplay. Verify Both runners path persistence, disposable install/restore/cleanup, current restore point, preflight conflict stop and existing pending-native-target guard where safely testable. Verify one user guide and required package files. Skip any destructive or conflict fixture test that cannot be performed safely. R52 is a candidate, not a promoted baseline.
