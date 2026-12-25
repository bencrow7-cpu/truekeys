# Trukey Baseline 6 — R42

## Approved baseline
- Tested candidate: R42 (shared Windows installer/editor integration)
- Source branch: `trukey-shared-r42`
- Tested source commit: `b4444fc3cc099c13ce935727221b216ab2d8e596`
- Successful [GitHub Actions run 51710120779](https://github.com/bencrow7-cpu/truekeys/actions/runs/51710120779)
- Verified Windows artifact: [trukey-r42-shared-windows-x64](https://github.com/bencrow7-cpu/truekeys/actions/runs/51710120779/artifacts/17820480497) (artifact ID 17820480497; subject to Actions retention)
- User approved promotion to Baseline 6 on 2026-12-24 (Pacific time).

## Acceptance results
19 focused manual checks: 18 Pass, 1 Partial, 0 Fail, 0 Skip.

| Area | Result |
| --- | --- |
| Unified installer | 5/5 Pass |
| VODKA editor access | 4/4 Pass |
| LMB editor access | 4/4 Pass |
| Both runners and persistence | 5 Pass, 1 Partial |

Both runners mode works. Bindings/Settings access, disposable-preset editor persistence, registered game path, validated runner paths, selected mode, R41 editor improvements, and preservation of confirmed mappings passed. Automated build and installer/editor checks passed; gameplay validation is outside this acceptance scope.

## Known non-blocking issue
On one runner, installation recognition was not immediate; launching the game was needed before the installer acknowledged the installation. The tester could not recall which runner was affected. Both runners mode worked and was the priority. Accepted as a minor issue; defer investigation to later installer maintenance. Do not infer a root cause or change working functionality for this promotion.

## Preservation
This promotion is documentation-only, based on the exact tested R42 source. No runtime, mapping, installer, editor, build workflow, or helper changes. Keep R41 editor improvements, the R35 mapping body, Baseline 5 (R40), and all earlier baselines intact. Existing baseline refs and candidate branches are not modified by this promotion.

## Final-production release requirement (deferred)
Remove or disable all Trukey-generated diagnostic logging in the final production release to avoid unnecessary CPU work, disk writes, and unused files (runtime, input/debug, VODKA/LMB integration, installer and editor). Do not remove essential settings, profiles, backup receipts, or on-screen error feedback. Keep diagnostics in development builds only; prevent unnecessary or empty log files in production. No logging changes are part of Baseline 6.
