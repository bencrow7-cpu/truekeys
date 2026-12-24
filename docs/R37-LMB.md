# Trukey R37 — unified Windows installer

Extract the entire ZIP, then open **truekeys.exe**. Select **VODKA** or **Larpmorebetter** at the top. The existing VODKA installation and bindings editor remain available. Larpmorebetter uses its own native loader module, helper and reversible config migration. No separately installed Python is required. Both runtimes use the same R37 INI mapping body, byte-for-byte identical to R35; only the header changes. The LMB runtime ignores VODKA-specific configuration modifications.

## VODKA
Choose your game folder using the established installation interface. Existing VODKA installation, update, uninstall and editor behavior remains unchanged. Keep Baseline 3 / R35 packages for rollback.

## Larpmorebetter (experimental)
R36 0.8.1 observed a matching title and bound GameInput slot with zero controls during early startup. R37 attempts activation only synchronously at DLL attach, checks known build, control count, bound imports, stock input/prompt code, existing TrueKeys and the runner environment, and refuses without a late retry when gates fail. This is not a proven loader handshake or gameplay compatibility claim. Modern TOML and legacy INI layouts are recognized; actual compatibility with other runner versions is unverified.

1. Close game and runner. Uninstall the R36 probe using its own installer, and remove other competing input mods before proceeding. Back up saves separately.
2. Launch truekeys.exe, select Larpmorebetter, browse to your runner directory (not game directory). Check (read-only) first.
3. Confirm game and runner closed, then Install. Only documented ownership settings are edited; previous bytes are backed up. No game executable, original DLL or save is replaced.
4. Launch normally. Check the input handoff and prompts; upload mods/trukey_lmb_r37.log plus any truekeys.log or truekeys-run*.log. If it refuses or launch fails, close and uninstall before continuing.
5. Select Uninstall / restore to restore the settings file and remove receipt-matching payloads. If the settings or files have been changed since installation, the uninstall refuses rather than overwriting changes. Reinstall by uninstalling first; the preconfigured LMB INI is not edited from the VODKA binding editor.

Optional manual command line from extracted package: `lmb-helper.exe "I:\larp-more-better"` (dry run), add `--install` or `--uninstall`. No Python installation needed.

CI tests the helper using a disposable fixture, checks the shared INI and verifies clean DLL refusal when no game is present. Live gameplay must still be tested.
