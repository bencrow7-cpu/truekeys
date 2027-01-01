# CNF stable baseline · RC4.3

CNF 2.0 is the priority runner for development and testing. The stable build is RC4.3 installer update 1 for Windows x64 for CNF 2.0 (`cnf-ee424ca0e9`) and game 1.0.2.1. It uses the [TrueKeys 0.7.1 CNF code](https://github.com/FiveNine/truekeys/tree/v0.7.1) with Swingers controls and RC4.2 prompt corrections.

[Download Windows x64](https://github.com/bencrow7-cpu/truekeys/releases/download/cnf-rc4.3-installer1/TrueKeys-CNF-RC4.3-Installer1-Windows-x64.zip) · [Source ZIP](https://github.com/bencrow7-cpu/truekeys/archive/refs/tags/cnf-rc4.3-installer1.zip) · [SHA-256](https://github.com/bencrow7-cpu/truekeys/releases/download/cnf-rc4.3-installer1/SHA256SUMS.txt)

**Optional CNF Owned Add-on v0.0.3** — If `bin\avrt.dll` is missing, setup asks before installing [LinkLinLink’s add-on](https://github.com/LinkLinLink/cnf-owned-addon/releases/tag/v0.0.3). **No** (default) installs TrueKeys alone. **Yes** adds support for the Ultimate Edition Upgrade and Vice City Pack by changing local license checks. Use only for content you own. The add-on may write `logs\cnf-owned-addon.log` independently of TrueKeys. **Cancel** leaves files unchanged. A supported existing add-on is preserved. Unknown DLLs stop installation.

[Build instructions](../BUILD-NOTES.txt) · [Optional add-on source](../vendor/cnf-owned-addon) · [Previous release](https://github.com/bencrow7-cpu/truekeys/releases/tag/cnf-rc4.3)

## Install or upgrade

1. Close the game, CNF and the previous editor. Keep the existing AVRT files and `TrueKeys-CNF2-backup` folder in place.
2. Extract the entire Windows package to a writable folder outside the game and CNF. Keep `truekeys.exe` and `CNFSetup.exe` together.
3. Run `truekeys.exe`. On **Install**, select the CNF folder containing `launch.cmd`, choose **Check files** and verify the game path.
4. For RC2 through RC4.2, select **Update to RC4.3**. If you expected an upgrade and only see **Install**, recheck the selected folder and backup before continuing. If RC4.3 is already installed, no action is needed.
5. Close the editor and start CNF with `launch.cmd`.

Upgrades save a copy of the current INI and previous starter, then replace only `bin\avrt_truekeys.dll`. The shared loader, existing AVRT add-on, game files and saved bindings stay in place. A fresh install disables VISE keyboard mapping. Keep only one keyboard mapper active.

## Controls

Use **Pause → Key Bindings** or the **Settings** fallback. Use the desktop editor for advanced bindings with CNF closed. [Baseline controls](../config/truekeys-stable.ini) include right-click for NPC lock-on, middle-click for NPC interaction and P for the pressure meter. F11 opens the CNF overlay and F4 hands the mouse to a separate overlay. Scripted prompts may still show a different key.

## Recovery

With the game and CNF closed, **Roll back CNF update** restores the previous verified starter and retains the current INI. **Restore original files** removes TrueKeys and restores the pre-install files, including AVRT. Use the new installer for removal. It removes the DLLs it added.

## Verification

**In-game testing · January 1, 2027** — All functions tested so far worked as expected on CNF 2.0 with RC4.3. Testing has been limited, and coverage of other configurations and third-party add-ons remains incomplete.

The new installer passed 37 setup tests, including cancellation, standalone installation, opt-in, conflicts and removal. Live Windows testing of this installer is pending. Use `CNF-Tests.html` for gameplay checks.

Windows ZIP SHA-256 `6da4446414de2a78934872c1152812f7f02e84b2a4574cbbd5224f8a9742c30d`. [File checksums](../SHA256SUMS.txt).

[Previous VODKA guide](https://github.com/bencrow7-cpu/truekeys/blob/9591e1ce8aa3989b661add8a8a10c7ad15de7ff4/docs/STABLE.md)
