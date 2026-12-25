# Swingers Edition RC2 (R43): VISE overlay compatibility test

Derived from RC1 commit 2e503040e32ccc74bdf3dc4c9ccfed2a52dce346.
Keep Baseline 6 and RC1 intact. Windows candidate only, not a final release.

- VISE already opens/closes its own menu on physical F4 (VISE 0.9.10).
  New [options] overlay_key = F4 also toggles Trukey's manual input handoff.
- Native AIM moved from F4 to the previously unused NumDecimal slot; all 16
  RMB aliases and related documentation move together. This is an internal
  mapping change, not a new requested physical aim binding. F2/F3/F7 remain
  unassigned. Every other R35 mapping line is preserved exactly.
- Handoff adapted from upstream FiveNine/truekeys PR #240, GPL-3.0:
  neutralize game action reads, release virtual keys and cursor, suppress mouse
  look and clear queued input while open. No new controller mapping or VISE
  plugin/runner modification. The editor identifies the new option.
- This is a manual shared hotkey, not direct VISE ABI state detection. Use F4
  for both opening and closing, starting with the VISE menu closed. Insert,
  controller opening or closing from another VISE shortcut is not synchronized;
  if out of sync restart with the menu closed. Without VISE installed the key
  still toggles the Trukey handoff; leave overlay_key blank to disable.
- Compatibility across VODKA and LMB, live cursor behavior, F7/F2/F3 inactivity,
  and physical NumDecimal behavior need live verification. Do not claim fixed
  before repeated in-game checks. Existing RC1 deferred installer recognition
  and production validation remain unchanged.

Extract the whole Windows artifact into a new folder. Close the game and both
runners, use the existing Both-runners check/install workflow. Keep existing
backups and runner settings; do not enable an extra input mapper. Use F4 five
times open/close, move/click/scroll in VISE and check gameplay doesn't react.
After closing, check RMB aim and release, LMB, movement, wheel, N, V, Space
and controller handoff; repeat in each runner. If any input is stuck, stop
and return to the verified Baseline 6 with its original config.
