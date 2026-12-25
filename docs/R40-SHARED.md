# Trukey R40 — installer ownership preflight

Baseline 4 is the exact R39 commit, preserved without gameplay changes.
R40 retains the R39 game runtime source and R35 INI body, including controller
thresholds and PADTRACE. Only the installer, helper, fixtures and documentation
are changed. Windows CI rebuilds the runtime from the same source.

Close both runners and the game. Extract the full package, select Both runners,
choose LMB folder and shared game folder. Optionally select the actual VODKA
executable (not a generic launcher unless it is the executable being launched).
Check (read-only) before Install. No R39 uninstall is required.

The helper inspects selected roots plus direct mods, plugins and mods/plugins
directories. It does not recursively scan arbitrary folders, infer loaded
modules from filenames, or delete or disable third-party input mods.
Known native mapper names (including exact case-insensitive native_input.dll)
stop Check/Install before game updates. Verified R37 files eligible for
migration are exempt only at their exact archived paths.
The VISE core is not blocked. Optional vise-mnk.asi or .dll variants are
reported with their enabled setting if a recognized config is present. On or
unknown is a warning for review, not proof of active interference. Nothing is
changed in VISE. Its backend/fallback state needs live logs to verify.

The optional VODKA executable selection reports bindings.ini beside that
executable, the shared game default, and an inherited environment hint if
present. These are candidate paths, not proven active paths. External
candidates are read-only; the existing installer prepares only the game's
default bindings.ini and the unchanged runtime uses the launcher-provided
path at startup when available. VODKA-only page also provides read-only
preflight. This is a bounded Windows GUI installer check, not a universal
runtime mod detector or a CLI guard.

Current settings and pre-R39/R38 backups remain intact. R40 creates a separate
backup, verifies older active receipts and original settings checksums, and
makes numbered revisions on changed-profile reapply. Restore only affects the
latest pre-install runner settings when checksum matches. It does not remove
the game loader or restore a separate R37 DLL.

Do not install artificial conflict DLLs into the live game; automated fixtures
exercise rejection, preserved files and migration. If a conflict is reported,
verify which mod is active and use its supported disable procedure separately.
