# Third-party content

## Kenney "Input Prompts" 1.5a: CC0 1.0

By Kenney (www.kenney.nl), public domain (Creative Commons Zero). License text:
`assets/kenney/License.txt`.

- `assets/kenney/`: controller button pictures (Xbox Series set) and the mouse scroll picture,
  used as they are.
- `assets/keycaps/`: the keyboard and mouse keycaps are Kenney's "Keyboard & Mouse" pictures with
  their see-through labels filled dark and their content scaled up 20%.

## The bindings editor: ClearW0lf's truekeys editor, GPL-3.0-or-later

The app's Bindings tab (`installer/src/editor/`) is ported from ClearW0lf's truekeys keybind
editor, a JavaScript editor for `truekeys.ini` released under the GNU GPL version 3 or later and
used here under version 3: its lossless ini handling, the per-state model of what each key does, its
edits, presets and checks, the keyboard layout data, and the way saves while the game runs hold
`[native]` changes back. Thanks to ClearW0lf.

## DejaVu Sans Bold: Bitstream Vera / DejaVu license

The trigger pressure meter's letters (`crates/controls/src/meter_font.rs`, made by
`tools/build_meter_movie.py`) are DejaVu Sans Bold outlines, flattened to polygons. DejaVu fonts
are free to use, change and pass on under the Bitstream Vera Fonts license (with the DejaVu
changes in the public domain); the font file itself is not included. Arev / Bitstream Vera
copyright (c) 2003 Bitstream, Inc.; DejaVu changes are in the public domain.

## Our own drawings

The numpad keycaps (`Num0`–`Num9`, `NumAdd`, `NumSub`, `NumMul`, `NumDiv`, `NumDecimal`) and the
stick pictures in `assets/keycaps/sticks/` (built from the keycaps above) are part of this
project (GPL v3.0). The numpad labels are set in Noto Sans (SIL Open Font License 1.1); the font itself
is not included.

## R41 layered editor corrections

Adapted from GIGIGIGIbaby's TrueKeys draft pull request #258, head
2d25e045bda2ac4a370930991ab80876d7d90cfa,
https://github.com/FiveNine/truekeys/pull/258 (GPL-3.0).
The editor's original ClearW0lf attribution remains above.


## Manual overlay handoff
Adapted from Vausito, FiveNine/truekeys PR #240 (GPL-3.0), head 47f49ba9a7f35fe10d3343a6f515a174b53e9adb: https://github.com/FiveNine/truekeys/pull/240 . RC2 adds configurable physical-key polling, release gating and candidate-specific alias migration.

## CNF Owned Add-on v0.0.3

LinkLinLink, GNU GPL v3. See LICENSE and the [upstream release](https://github.com/LinkLinLink/cnf-owned-addon/releases/tag/v0.0.3).
The unchanged AVRT.dll is embedded as avrt_owned.dll. Corresponding
source is included under vendor/cnf-owned-addon in the release source tree.
Only enable it for content you own. It has independent logging.
