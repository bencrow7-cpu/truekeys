# Baseline 7 — Swingers Edition RC2 (R43)

Approved by the project owner after eight successful manual overlay checks (VODKA and LMB).

- Frozen source: `trukey-baseline-7`, commit `28dad856728ab31c0e8d67457d2fc042a6154f51`.
- Original candidate: `trukey-swingers-rc2`.
- Optimized Windows build: https://github.com/bencrow7-cpu/truekeys/actions/runs/51739852340
- Artifact: https://github.com/bencrow7-cpu/truekeys/actions/runs/51739852340/artifacts/17830654330

| Manual check | VODKA | LMB |
|---|---|---|
| F4 repeatedly opens/closes VISE | Pass | Pass |
| Overlay clicks, scrolling and movement isolated from gameplay | Pass | Pass |
| Normal aiming, movement and camera control resume | Pass | Pass |
| No stuck inputs or unexpected F2/F3/F7 actions | Pass | Pass |

Scope: F4 manual overlay handoff, not a full gameplay regression certification.
No automatic VISE ABI detection is claimed. Baseline 7 preserves the tested RC2
mapping, including the native AIM alias on NumDecimal. The prior R42
installer recognition issue remains a separate development item. Baseline 6
and Baseline 7 refs are not to be advanced as part of candidate development.
