# Baseline 14 — TrueKeYs Swingers Edition RC11 (R52)

> Historical baseline record; current approved release is [Baseline 17 / 1.1](BASELINE-17.md). Status statements below describe the original acceptance period.

**Status:** Owner approved December 25, 2026 after 9 Pass / 0 Fail / 0 Partial / 0 Skip. Latest public test pre-release, not final release.

- [Frozen baseline](https://github.com/bencrow7-cpu/truekeys/tree/trukey-baseline-14), commit `6f4afc9434d3425dabbb614a3640ba40b3cea669`.
- [Optimized Windows build](https://github.com/bencrow7-cpu/truekeys/actions/runs/51867162111): all automated gates passed; exact mapping body retained. Six new backend tests passed.
- [Public test release 4](https://github.com/bencrow7-cpu/truekeys/releases/tag/baseline-14-r52-test.4) — original artifact 17880003687, 11,789,753 bytes, SHA-256 `c2d437ab6b6fcb9f8effb511f35a6659b4773b2fd151f023d64d8e70c8640e20`. [Publication workflow](https://github.com/bencrow7-cpu/truekeys/actions/runs/51869058615) verified the original ZIP, uploaded asset and exact frozen tag. No recompilation.
- Lean ten-file Windows package, one consolidated user guide; retained VODKA/LMB/Both behavior and accepted gameplay controls. No new independent runner.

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


No notes or failures. Historical acceptance and build detail: [Baseline 13](BASELINE-13.md).

## RC12 / R53 release-readiness milestone

Review the remaining adapter boundaries and validated ownership/preflight and target handling, plus final compatibility, documentation and regression gates. No speculative gameplay remapping, no third runner placeholder, no repeat build solely for metadata. Preferred V melee door kick remains deferred. Owner authorized separate public candidate and one optimized Windows build if justified.
