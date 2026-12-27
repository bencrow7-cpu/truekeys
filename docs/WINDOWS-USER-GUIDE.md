# TrueKeYs Swingers Edition — Windows user guide

Official 1.1 is owner-approved Baseline 17, Windows x64, with VODKA as the active target. No game files are included.

> [!WARNING]
> **LMB (Larp More Better) runner compatibility is currently broken following recent project changes.** A compatibility fix and in-game verification are required before LMB can be supported again. Use VODKA for the current release. The legacy LMB/Both installer paths remain for compatibility and restoration purposes; their presence does not mean LMB gameplay works.

**[Download the verified Windows x64 release](https://github.com/bencrow7-cpu/truekeys/releases/download/swingers-edition-v1.1.0/TrueKeYs-Swingers-Edition-1.1-Windows-x64.zip)**. See [1.1 quick guide](V1.1-USER-GUIDE.md). The earlier [1.0 release](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.0.0) remains unchanged.

## Supported game build

The original frozen R53 source documents the supported `game.exe` SHA-256: `e95020b2fa4a721db3df59fdecf75621730ac559d8835252f6c3b658d5a08993`. The installer checks the supported build. Do not attempt to bypass that verification.

## Install or update

1. Download, extract the entire ZIP to one folder, and leave all files together. Close the runners and game. Independently back up custom bindings, profiles and any needed installation restore points; installation replaces the active INI with the exact supplied 1.1 defaults.
2. Open truekeys.exe and choose VODKA for current installations. Select the actual game directory. The optional VODKA executable path enables read-only adjacent bindings/mod-folder inspection. Alternate-launcher active binding detection is retained. Do not select LMB or Both for new gameplay installations until the LMB compatibility fix is verified; existing legacy installations can still be inspected for restoration.
3. Check disk recognition and use Check (read-only) to inspect before installing. Resolve any reported ownership conflict; do not force two input mappers to operate simultaneously. The installer does not require a game launch to recognize its current package. In VODKA, changing the game folder or optional executable requires a check of that target before Install/Update or Uninstall becomes available. A failed preflight displays Stopped and disables install until a successful recheck; uninstall remains available for an inspected installed target when needed to remove the runtime.
4. Once paths and status are correct, close the runner and game, confirm they are closed when prompted, and choose Install/Update. Open Bindings and Settings to verify the selected game directory.
5. Start the game through your normal runner. Existing approved gameplay controls, F4 VISE and Backspace navigation/recovery remain unchanged.

## Bindings and settings

The Bindings editor searches native action names plus learned contextual descriptions. Expand Conditional gameplay mappings for actual matching entries in the loaded INI, including custom keys and blocked overrides. The conditional reference is read-only. The editor also offers coordinated whole-key relocation with dependency preview and an unused-destination guard. Selective relocation of protected runtime-owned shared routes is not verified. See the [1.1 mapping reference](BINDINGS-1.1-REFERENCE.md). Save edits using the editor and verify runtime reload. Pending native changes stay with the registered game folder until resolved; do not redirect them to another installation.

The separate installer data folder retains profiles, settings, backups and pending edits. Back up your data and custom INI before a version update. Do not delete unknown files or profiles during cleanup.

## Restore and cleanup

VODKA's uninstall and LMB/Both's Restore LMB settings are different operations. Restore LMB settings restores the latest pre-install runner settings; it does not remove the shared runtime. If the runtime setup completes but runner installation fails, the report identifies partial completion. Check actual disk and runner status before retrying or restoring; no automatic rollback is claimed. Close the game and runners before mutation/restore. Use disposable test installations to verify installation, cleanup and restoration.

Remove obsolete installation backups (LMB/Both) is explicit and irreversible for qualifying superseded snapshots only. It requires a valid latest R40 receipt, original settings checksum and matching current settings. It retains the latest verified restore point, native archives, unknown files, redirected paths, invalid or missing receipts, and profiles. It does not modify shared game files, original loader, active runner settings or VODKA settings. No removal occurs during Install or Check. Review skipped-path notices and any .trukey-cleanup-* staging directory if there is an I/O error. Independently retain needed historical backups before cleanup.

## Known scope and support

Standing TV LMB entry remains unresolved; use a physical controller to enter where available. RC5 passed the other standing-TV controls; these were skipped in RC6. Aimed firearm strikes and melee-equipped V door kicks are not development objectives. No new runner support or measured FPS increase is claimed. Ordinary production logs, automatic recordings and diagnostic hotkeys are disabled; configuration status and fatal startup reporting remain. Old logs are not automatically removed.

If you report a problem, include release/build version, selected runner mode, affected action or setting, expected/actual behavior and whether it also occurs on the latest accepted baseline. Do not share private paths or game files unnecessarily.

[Official stable download](https://github.com/bencrow7-cpu/truekeys/releases/tag/swingers-edition-v1.1.0) · [Current roadmap](FINAL-RELEASE-REQUIREMENTS.md) · [Changes](CHANGELOG.md) · [Baseline 17 verification](BASELINE-17.md).

The included LICENSE.txt and THIRD-PARTY.txt contain required notices. SHA256SUMS.txt verifies package files. BUILD-PROVENANCE.txt identifies the exact CI commit and run; gameplay status in that file reflects CI time, not subsequent manual acceptance.
