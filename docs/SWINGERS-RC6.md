# TrueKeYs Swingers Edition — RC6 (R47), Windows x64

**Release candidate, not a final release.** Based on approved Baseline 9 (RC5/R46).
RC6 updates presentation and documentation. The R47 candidate header is the only
configuration change. Runtime, VISE overlay, runner ownership, installer actions,
editor persistence and restoration logic are unchanged.

## Install and test

1. Close the game and both runners. Back up any personally customized bindings
   and the existing `truekeys-data` folder before updating. Candidate installs
   intentionally replace the active INI with the candidate default; existing
   profiles and backups are still available.
2. Extract the entire `TrueKeYs-Swingers-Edition-RC6-Windows-x64.zip` into a folder.
   Keep `truekeys.exe`, `truekeys.dll`, `lmb-helper.exe`, `truekeys.ini` and
   `input_icons_truekeys.gfx` together. When moving the installer, keep its existing
   `truekeys-data` folder alongside it for settings, profiles and backups.
3. Open `truekeys.exe`. Select VODKA, LMB or Both runners and confirm the existing
   runner/game paths. Follow the Install tab. The game folder contains the game's
   executable, not the runner's executable. In LMB/Both modes choose Check (read-only)
   before Install. Do not start the game until installation finishes.
4. Check the disk status before launching the game. Use Bindings and Settings from
   the same app, irrespective of runner. Save a disposable preset or back up/revert
   any test changes; the live runtime confirms reload.
5. Launch each supported runner individually. F4 opens/closes VISE; Backspace
   navigates to the parent menu and exits at the root. Gameplay input remains
   blocked while the overlay is open, and recovers when closed.

No Trukey diagnostic logs should be created or updated during normal gameplay
with the production runtime. `truekeys-status.txt` is required functional
status, not a diagnostic log. Do not delete settings, profiles, receipts or
backup files; unrelated runner/VISE logs remain independent.

### Restoration

Use Restore LMB settings in LMB/Both mode to restore runner settings; this
does **not** remove the shared game runtime. To uninstall the shared runtime,
close game/runners and use the Uninstall action in the game installation tab.
Back up customized bindings first. Existing backup and restoration mechanisms
are unchanged from approved Baseline 9. Verify restoration on a disposable
installation if possible; avoid removing the only working copy.

### Acceptance

Verify exact product name in window title, shared top bar, installation status
and Windows executable Properties > Details. Confirm all three runner modes
and access to Bindings/Settings. Check recognition, runtime recovery, installer
and editor persistence, diagnostic suppression, and restoration as relevant.
No FPS claim is made. Final release requires manual acceptance.
