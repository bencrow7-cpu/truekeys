# Baseline 8 — Swingers Edition RC4 (R45)

Approved by the project owner after all 16 scheduled manual checks passed.

- Frozen source: `trukey-baseline-8`, commit `68e20251218a506600b15ca48ccbaae98941aee3`.
- Original candidate: `trukey-swingers-rc4`.
- Optimized Windows build: https://github.com/bencrow7-cpu/truekeys/actions/runs/51745995407
- Artifact: https://github.com/bencrow7-cpu/truekeys/actions/runs/51745995407/artifacts/17833890383

| Manual check | VODKA | LMB |
|---|---|---|
| F4 repeatedly opens/closes VISE | Pass | Pass |
| Backspace navigates to parent menu | Pass | Pass |
| Gameplay inputs blocked during submenu navigation | Pass | Pass |
| Backspace exits top-level VISE | Pass | Pass |
| Movement, aim and camera resume after Backspace exit | Pass | Pass |
| Alternating F4/Backspace exits no stuck inputs | Pass | Pass |
| No unexpected F2/F3/F7 or gameplay actions | Pass | Pass |
| Installer recognizes installation before game launch | Pass | Pass |

Scope: the above user-reported checks, not full gameplay certification.
RC4 preserves RC3 installer recognition and the exact Baseline 7 mapping body.
Baseline 8 and earlier baseline refs must not be advanced for development.
