# Baseline 15 — RC12 (R53), official v1.0.0

> Historical baseline record; current approved release is [Baseline 17 / 1.1](BASELINE-17.md). Status statements below describe the original acceptance period.

Owner approved after 10 Pass / 0 Fail / 0 Partial / 0 Skip consolidated real-environment checks on December 25, 2026 (Pacific time).

- [Official stable release](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.0.0) and [frozen source](https://github.com/bencrow7-cpu/truekeys/tree/trukey-baseline-15).
- Exact build commit `7a2e21683c176da3de4b0b5d64fc990f7e21cd1f`, identical source tree to candidate `6ca3d04b282a56fb0a74fae3f2898c3623097271`.
- [Original optimized Windows run 51870461832](https://github.com/bencrow7-cpu/truekeys/actions/runs/51870461832): 19/19 CI steps, five new Rust tests, retained gates, 204 control and 86 runtime tests in both development and production.
- Original artifact 17881712710; ZIP `TrueKeYs-Swingers-Edition-RC12-Windows-x64.zip`, 11,792,653 bytes; SHA-256 `2889139e5ecf66892395139d38a44515c2c297b4795246fb42c4510c90232ce1`.
- [Publication-only workflow 51883340717](https://github.com/bencrow7-cpu/truekeys/actions/runs/51883340717) passed; downloaded and verified original artifact, uploaded and reverified exact ZIP before publishing. No recompilation or repackaging. Candidate identifiers in the package intentionally remain unchanged. Public test releases remain available.

## Owner acceptance

| Mode | Passed groups |
|---|---|
| VODKA | Prelaunch recognition/check/install; readiness invalidation on changed paths and correct recheck; disposable uninstall preserves editor target; gameplay, save/reload, F4/Backspace |
| Larpmorebetter | Prelaunch recognition/check/install; disposable install/cleanup/restore; gameplay, save/reload, F4/Backspace |
| Shared | Mode/path/profile/settings persistence; pending native changes guard cross-target operations; approved branding and no new Trukey diagnostic logs during normal gameplay |

## Accepted scope and deferred limitations

VODKA and Larpmorebetter, with Both runners as shared mode, not a third runner. Future additional integrations require a specific compatible target. Preserve R48 mapping body (unchanged through R53), including V firearm and LMB melee/unarmed door kicks. Preferred V door-kick with melee weapons remains deferred after R49 survival-knife failures in both runners. Historically unverified contextual actions, including dedicated grapple turn, remain unverified. No measured FPS claim, no claim of comprehensive gameplay coverage. Existing profiles, settings, restoration point and essential files protected; independently back up before installation/removal.

## Follow-on development

Bindings Editor and Contextual Labeling Overhaul begins separately after this release. No frozen baseline or official package changes; no speculative remapping. See [roadmap](FINAL-RELEASE-REQUIREMENTS.md).
