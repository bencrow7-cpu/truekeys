# Baseline 17 — TrueKeYs Swingers Edition 1.1

Owner-approved 2026-12-26 (Pacific). VODKA production baseline with a documented standing television limitation. Baseline 16 development source and the original 1.0 stable release are retained unchanged.

## Acceptance and scope
RC6 source: `9289b1b784262308be2b211dce6067007e04bdd2` ([successful CI](https://github.com/bencrow7-cpu/truekeys/actions/runs/52037543637)). RC6 focused results: **7 pass, 2 fail, 4 skip**. Native Up/Left and Down/Right menu navigation, physical controller navigation, alternate VODKA profile detection, reversible binding save, save-and-close, and failed-save protection all passed. Standing television initial LMB and repeated LMB entry failed. TV power/channel/volume, TV exit/recovery, controller-to-KBM television switching and normal LMB/RMB outside TV were skipped, not newly verified.

The RC6 runtime detected the VODKA profile and loaded zero configuration problems. Script activity owner was observed across a classifier transition, but the captures did not establish a unique standing-TV entry action. No raw diagnostic data is included in the release.

## Exact production delta
- Retain Baseline 16 (RC5) gameplay mappings, including the validated six-action script owner gate; retain RC6's native directional conversion and safe VODKA launcher profile handling, plus binding save/close and external-edit protection.
- Remove only the RC6-specific r59 television entry experiment and its opt-in section; restore the original Baseline 16 gate and press behavior. Do not change the accepted default gameplay keybinds.
- Build with `standin,production`; ordinary logs, automatic diagnostic captures and diagnostic keys are disabled, even if an older saved INI requests logging. The small configuration status file and fatal-startup error reporting are not ordinary diagnostic logging.
- Use the exact release INI and back up prior active custom bindings on installation. Existing profiles and the earlier release remain available.
- Retain all historical regression gates with the deliberate RC6 experiment removal and non-logging binary checks substituted for diagnostic-only assertions. One optimized production build. CI does not certify an independent in-game retest of the final production binary.

## Known limitations and development policy
Standing TV LMB prompt/entry remains unresolved. Use the controller to enter the TV context where available; prior RC5 user testing confirmed other standing television functions, not a new production retest. Aimed firearm strikes and melee-equipped V door kicks remain excluded objectives. Additional runner development is deferred. **Post-release status (2026-12-27):** The project owner reports that recent changes have broken LMB (Larp More Better) runner compatibility. A fix and in-game verification are required before LMB is supported again. Use VODKA for the current release. LMB/Both legacy installer and restoration paths remain; their presence does not establish gameplay compatibility. The exact regression cause is not yet established. Upstream #306 and #318 remain deferred due to custom shortcut semantics.

No repeated speculative builds. Reopen deferred issues only with substantive new evidence, consolidate meaningful work, and limit manual testing to changed behavior. Preserve the full automated gates.

Production release: [official 1.1](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.1.0). Exact source commit, CI run, cache result and artifact checksums are recorded in the shipped BUILD-PROVENANCE.txt / SHA256SUMS.txt and Actions run.

## Published release verification
- Exact production source: [`e87fa484054c50651e910f75de3585098d862758`](https://github.com/bencrow7-cpu/truekeys/tree/e87fa484054c50651e910f75de3585098d862758); frozen tag `swingers-edition-v1.1.0`.
- [Successful optimized Windows CI](https://github.com/bencrow7-cpu/truekeys/actions/runs/52041103577), warm dependency cache, approximately 4m08s; 218 control and 87 runtime tests passed in each of development and production (610 total). All retained installer/editor/packaging/frozen-helper gates passed.
- [Verified Windows x64 ZIP](https://github.com/bencrow7-cpu/truekeys/releases/download/swingers-edition-v1.1.0/TrueKeYs-Swingers-Edition-1.1-Windows-x64.zip), 11,861,625 bytes, SHA-256 `f1cee748fc4d426b336ac602169dddf4105743c24babb6c2af4a4f1012e54f50`.
- Public `main` synchronized to the released source plus updated online documentation. No new build or release asset; final production gameplay not independently retested.
