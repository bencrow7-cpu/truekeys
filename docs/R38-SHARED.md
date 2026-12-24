# Trukey R38 shared runner installation

Close both runners and the game. Extract all files. Run truekeys.exe,
select Both runners, then select the LMB runner folder and common game
folder. Check (read-only) first, re-tick the closed confirmation, then Install.
The Larpmorebetter-only page uses the same shared loader and keeps VODKA
compatibility enabled; the VODKA page uses the existing installer.

R38 uses only the game-directory FidelityFX stand-in, one candidate INI,
and one icon library. The separate R37 LMB module and receipt are archived
under the runner's trukey-r38-runner-backup folder after checksum validation.
If a previously installed file or the settings have changed, the migration
stops rather than overwriting them; resolve that conflict before continuing.
Unrelated mods and logs stay in place. Restore LMB settings does not remove
the shared loader or reinstall the archived R37 adapter. The backup is
retained; inspect/archive it before a subsequent fresh install.
Do not install another input mod at the same time.

The installer prepares the documented pad input profile and disables
recognized LMB native keyboard/driving switches. The shared INI is
byte-identical to R35 except the header, including host_pad=auto.
A matching LMB pad environment prevents VODKA-specific runtime writes.
No live game or controller validation is implied by the Windows build.
Close one runner before opening the other; no uninstall/reinstall is needed
if both load the shared stand-in correctly.

If a controller fails, report which runner, game startup, whether controller
prompts appear, and the newest shared game-directory truekeys-run*.log.
