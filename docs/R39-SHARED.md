# Trukey R39 shared runner installation

Close both runners and the game. Extract the entire package, run truekeys.exe,
select Both runners, then choose the LMB runner folder and common game folder.
Check (read-only), confirm both are closed, and Install. No R38 uninstall is
required. One game-directory stand-in, one INI and one icon library are retained.
The LMB-only page also preserves VODKA compatibility.

R39 leaves the R38 backup directory and receipt untouched. Changed runner
settings are accepted after validating the previous receipt and backup; only
the known native input ownership settings are prepared. The exact pre-R39
settings are backed up. Verified R37 adapter files are archived (not deleted
without a copy), even if the runner changed unrelated settings. Modified adapter
files, invalid receipts or competing input mods remain a hard stop.
Reapplying a changed input profile makes a new numbered backup. Restore LMB
settings restores the latest pre-install snapshot only if its current checksum
matches the receipt. It never removes the shared game runtime or restores a
separate R37 DLL. Older backups can be retained or restored manually.

The INI body, device thresholds, selection/filtering and gameplay mappings are
identical to R38/R35. R39 PADTRACE reports cumulative **frames** for the first
120 seconds of the input step, every five seconds and on first observations:
writer (any raw pad writer), raw_active (button/axis above existing threshold),
suppressed_button (active button suppressed by existing logic), qualified
(existing pad_seen), unfocused, kbm_activity, quiet_wait, auto_unavailable.
Reasons may overlap; the counters are not device IDs or proof of physical
controller input. Reports also show the auto mode/readiness, focus, actual
pad_mode and quiet age before the current step. No keystrokes or raw values
are recorded by this new diagnostic. The counters stop after the window.
No startup behavior or timing change is claimed.

If a controller fails, leave mouse/keyboard idle briefly, press the controller,
and retain the newest truekeys-run*.log from the shared game directory.
Compare against a successful launch. Runtime gameplay is not verified in CI.
