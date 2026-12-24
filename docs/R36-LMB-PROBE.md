# Trukey R36 — Larpmorebetter loader validation

R36 is a **separate, diagnostic-only LMB package**. It does not replace the R35 VODKA package, enable TrueKeys in LMB or change the runner's settings. All R35 controls and Baseline 3 remain unchanged.

## Supported installation layouts (not verified runtime versions)

- Modern: runner folder with `larp-launcher.exe` and `lmb.toml` (0.8-family, first user test 0.8.1).
- Legacy: folder with `launcher.cmd` and `options.ini` (0.5–0.7-family). The probe refuses unknown directory layouts.
- Later versions/forks: layout alone is insufficient to claim compatibility. Test the probe first.

The user verified R35 read-only preflight on LMB 0.8.1. The settings require changes for a future active input owner, but the probe does not apply them. Do not run an active native input replacement alongside another input owner.

## Why a probe instead of loading the TrueKeys runtime immediately?

TrueKeys' existing stand-in starts from the title DLL loader after its imports are bound. JF Native Controls uses a separate runner mod loader and a title-image mapping notification. Its startup timing and prompt ownership are not interchangeable with TrueKeys'. The probe uses ordinary Windows enumeration and reads only PE-header/build identification, control-table initialization state, and whether the known GameInput import looks bound. No hooks, no game writes, no input interception. Polling and loader notifications registered from a worker after DLL attach cannot establish the exact pre-entry hook window. A missing mapped image can mean the runner uses a different mapping mechanism. The result is evidence, not proof of game compatibility.

## Test on LMB 0.8.1

1. Close the game and launcher. Keep your normal VODKA / R35 installation untouched.
2. Extract the R36 LMB probe artifact, including `lmb_install.py` and `trukey_lmb_probe.dll`.
3. In PowerShell, from the extracted folder:
   - Dry run: `py -3 .\lmb_install.py "I:\larp-more-better"`
   - Install only the probe: `py -3 .\lmb_install.py "I:\larp-more-better" --install-probe`
4. Launch through LMB as usual. Reach gameplay if possible, wait at least 20 seconds, then close. No need to change any native controls.
5. Upload `I:\larp-more-better\mods\trukey_lmb_probe.log`. Verify its modification time is from this run (an older log may remain from previous tests).
6. With launcher and game closed, remove the probe:
   `py -3 .\lmb_install.py "I:\larp-more-better" --uninstall-probe`
   The installer verifies the installed DLL hash and leaves the diagnostic log and unrelated mods intact.

The probe runs for up to 90 seconds. Its presence must not alter native gameplay. If launch fails, close the runner and uninstall the probe immediately. Do not attempt to load the R35 stand-in from the mods folder.

## Promotion gates for a dedicated active installer

1. Verify probe loads across runner families and see whether a safe pre-initialization window exists. Polling is not a final loader handshake.
2. Validate loader timing, bound imports, supported title build, existing hooks / duplicate input owners, and correct settings/log location. Fail closed if unknown.
3. Develop active native TrueKeys adapter and reversible settings migration. Only then enable gameplay input for the runner.
4. Validate boot, controller/keyboard handoff, prompts, overlay input capture, VODKA isolation, and uninstall/reinstall.
5. Add versions only after real testing. Never silently guess that a layout implies runtime compatibility.

Reference: https://git.gtahub.st/jfmmm/jf-pc-native-controls/ and https://github.com/FiveNine/truekeys/issues/189. No third-party code or game assets are included by the probe.
