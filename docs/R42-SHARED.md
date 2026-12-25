# Trukey R42 — unified installer/editor integration
Based on R41 commit dde2fb1b91cedea32bd029496eb478f877650a9e.
Baseline 5 (R40) and prior branches are unchanged. The runtime, mapping
body, R41 editor operations and R40 preflight/migration helper are unchanged.
Only the app settings and installer/tab integration are modified.

A successful LMB/Both check with a supported game, or successful install
with verified loader and INI, registers the selected shared game folder
in truekeys-data/settings.ini beside the installer. The mode and validated
runner/executable paths are also remembered there. This is installer-local
metadata, not a change to runner configuration. New extracted folders
have their own app data; old profiles/settings are not copied automatically.
A failed check/installation does not register the new folder. Restore
does not register a path. Binding and Settings tabs are available in every
mode; changing the mode does not install or uninstall anything.
During installation, switching modes/tabs and closing the window are blocked.
Binding edits wait for the normal safe application path. Registration
refuses switching to a different game folder while native changes are queued.

Close both runners and the game, extract the entire package, choose Both
runners, select the same runner and shared game folders as R40/R41,
run Check (read-only), confirm closed and Install. Then open Bindings
without restarting or switching to VODKA. Reopen the same installer to
verify the registered path and mode. Use disposable presets or discard
any edits; do not change confirmed mappings for testing. The R40 backup
format and preflight checks remain in use. No overlay or phone changes.
