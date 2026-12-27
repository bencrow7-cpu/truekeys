# TrueKeYs Swingers Edition — Windows user guide

RC13 / R54 is a post-release Bindings testing candidate derived from approved Baseline 15 (R53). It does not replace the stable release. Windows x64; VODKA, Larpmorebetter (LMB), and Both runners (a shared configuration for the two existing runners, not a third runner). Only the supported game build described in the repository is supported. No game files are included.

## Install or update

1. Download, extract the entire ZIP to one folder, and leave all files together. Close the runners and game. Independently back up custom bindings, profiles and any needed installation restore points; candidate installation replaces the active INI with the supplied candidate defaults.
2. Open truekeys.exe. Choose VODKA, Larpmorebetter, or Both runners. Select the actual game directory and, for LMB/Both, the runner directory containing lmb.toml or the legacy launcher, not the game directory. The optional VODKA executable path enables read-only adjacent bindings/mod-folder inspection.
3. Check disk recognition and use Check (read-only) to inspect before installing. Resolve any reported ownership conflict; do not force two input mappers to operate simultaneously. The installer does not require a game launch to recognize its current package. In VODKA, changing the game folder or optional executable requires a check of that target before Install/Update or Uninstall becomes available. A failed preflight displays Stopped and disables install until a successful recheck; uninstall remains available for an inspected installed target when needed to remove the runtime.
4. Once paths and status are correct, close the runner and game, confirm they are closed when prompted, and choose Install/Update. Open Bindings and Settings to verify the selected shared game directory. Switching runner modes does not require reinstalling the shared runtime.
5. Start the game through your normal runner. Existing approved gameplay controls, F4 VISE and Backspace navigation/recovery remain unchanged.

## Bindings and settings

The Bindings editor searches native action names plus learned contextual descriptions. Expand Conditional gameplay mappings for actual matching entries in the loaded INI, including custom keys and blocked overrides. Related function routes reveal native bundles, timing, aliases, and evidence-based labels. Use Move to another key (all related mappings) to preview a coordinated move across contexts to an unused key, then apply as one undo step. Reserved and runtime-owned combat keys cannot be relocated by this operation; the route reference is read-only for those keys. Use Swap in this state for the previous state-scoped swap. See the [Baseline 15 mapping cheat sheet](https://github.com/bencrow7-cpu/truekeys/blob/main/docs/BINDINGS-CHEAT-SHEET.md). Save edits using the editor and verify runtime reload. Pending native changes stay with the registered game folder until resolved; do not redirect them to another installation.

The separate installer data folder retains profiles, settings, backups and pending edits. Back up your data and custom INI before a candidate update. Do not delete unknown files or profiles during cleanup.

## Restore and cleanup

VODKA's uninstall and LMB/Both's Restore LMB settings are different operations. Restore LMB settings restores the latest pre-install runner settings; it does not remove the shared runtime. If the runtime setup completes but runner installation fails, the report identifies partial completion. Check actual disk and runner status before retrying or restoring; no automatic rollback is claimed. Close the game and runners before mutation/restore. Use disposable test installations to verify installation, cleanup and restoration.

Remove obsolete installation backups (LMB/Both) is explicit and irreversible for qualifying superseded snapshots only. It requires a valid latest R40 receipt, original settings checksum and matching current settings. It retains the latest verified restore point, native archives, unknown files, redirected paths, invalid or missing receipts, and profiles. It does not modify shared game files, original loader, active runner settings or VODKA settings. No removal occurs during Install or Check. Review skipped-path notices and any .trukey-cleanup-* staging directory if there is an I/O error. Independently retain needed historical backups before cleanup.

## Known scope and support

V door kick with a melee weapon remains deferred; working behavior is V with firearms, LMB when unarmed or melee-equipped. No new runner, unrestricted advanced-layer editor, or measured FPS improvement is claimed. Research labels preserve raw IDs and evidence levels; unknown functions remain unidentified rather than guessed. Normal production diagnostic logs remain suppressed; functional status, profiles and restoration metadata are retained.

If you report a problem, include candidate/build version, selected runner mode, affected action or setting, expected/actual behavior and whether it also occurs on the latest accepted baseline. Do not share private paths or game files unnecessarily.

Historical documentation, complete roadmap, candidate and baseline records: https://github.com/bencrow7-cpu/truekeys . Current public test releases: https://github.com/bencrow7-cpu/truekeys/releases .

The included LICENSE.txt and THIRD-PARTY.txt contain required notices. SHA256SUMS.txt verifies package files. BUILD-PROVENANCE.txt identifies the exact CI commit and run; gameplay status in that file reflects CI time, not subsequent manual acceptance.
