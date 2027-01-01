# CNF stable baseline · RC4.3

CNF 2.0 is the priority runner for development and testing. The stable build is the unchanged RC4.3 Windows x64 package for CNF 2.0 (`cnf-ee424ca0e9`) and game 1.0.2.1. It uses the [TrueKeys 0.7.1 CNF code](https://github.com/FiveNine/truekeys/tree/v0.7.1) with Swingers controls and RC4.2 prompt corrections.

[Download Windows x64](https://github.com/bencrow7-cpu/truekeys/releases/download/cnf-rc4.3/TrueKeys-CNF-RC4.3-Windows-x64.zip) · [RC4.3 source](https://github.com/bencrow7-cpu/truekeys/releases/download/cnf-rc4.3/TrueKeys-CNF-RC4.3-Source.zip) · [SHA-256](https://github.com/bencrow7-cpu/truekeys/releases/download/cnf-rc4.3/SHA256SUMS.txt)

The [stable branch](../README.md#build) contains the RC4.3 source and [build instructions](../BUILD-NOTES.txt). The attached `TrueKeys-CNF-RC4.3-Source.zip` has the same runtime and installer. GitHub’s automatic archives for the original `cnf-rc4.3` tag predate the source import.

## Install or upgrade

1. Close the game, CNF and the previous editor. Keep the existing AVRT files and `TrueKeys-CNF2-backup` folder in place.
2. Extract the entire Windows package to a writable folder outside the game and CNF. Keep `truekeys.exe` and `CNFSetup.exe` together.
3. Run `truekeys.exe`. On **Install**, select the CNF folder containing `launch.cmd`, choose **Check files** and verify the game path.
4. For RC2 through RC4.2, select **Update to RC4.3**. If you expected an upgrade and only see **Install**, recheck the selected folder and backup before continuing. If RC4.3 is already installed, no action is needed.
5. Close the editor and start CNF with `launch.cmd`.

Upgrades save a copy of the current INI and previous starter, then replace only `bin\avrt_truekeys.dll`. The shared loader, existing AVRT add-on, game files and saved bindings stay in place. A fresh install requires the supported local AVRT add-on and disables VISE keyboard mapping. Keep only one keyboard mapper active.

## Controls

Use **Pause → Key Bindings** or the **Settings** fallback. Use the desktop editor for advanced bindings with CNF closed. [Baseline controls](../config/truekeys-stable.ini) include right-click for NPC lock-on, middle-click for NPC interaction and P for the pressure meter. F11 opens the CNF overlay and F4 hands the mouse to a separate overlay. Scripted prompts may still show a different key.

## Recovery

With the game and CNF closed, **Roll back CNF update** restores the previous verified starter and retains the current INI. **Restore original files** removes TrueKeys and restores the pre-install files, including AVRT.

## Verification

**In-game testing · January 1, 2027** — All functions tested so far worked as expected on CNF 2.0 with RC4.3. Testing has been limited, and coverage of other configurations and third-party add-ons remains incomplete.

The original RC4.3 package keeps its name and checksums. The build passed 656 controls, host and runtime tests, 65 editor tests and 25 setup and recovery tests. These automated checks are separate from the in-game results above. Use the included `CNF-Tests.html` for in-game checks.

| File | SHA-256 |
| --- | --- |
| `TrueKeys-CNF-RC4.3-Windows-x64.zip` | `add908d1b5cb25dd4a6c544694a591359b1c1aa2aaa2c13c1fc57c3473ca87b4` |
| `TrueKeys-CNF-RC4.3-Source.zip` | `d6d92b53b3bf56765029d4c4ac7b5cbee0f679b465a72f46b36aff742d1ec622` |
| `truekeys.exe` | `ca14557687259d3517178b6ebeb56f498c2856933a29d3dc2e4b763953380c1e` |
| `CNFSetup.exe` | `e155af09de1d086d39d8fea4fe59d7778de1433962f3c8847a2a961ecc6b3d65` |

[Previous VODKA guide](https://github.com/bencrow7-cpu/truekeys/blob/9591e1ce8aa3989b661add8a8a10c7ad15de7ff4/docs/STABLE.md)
