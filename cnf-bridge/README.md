# truekeys for CNF

Makes [truekeys](https://github.com/FiveNine/truekeys) (native keyboard and mouse) work with the **CNF** build (`cnf.exe`, tested with `cnf-ee424ca0e9`).

CNF answers the DLL truekeys lives in by itself and never loads the file, so truekeys never starts there. This small DLL starts it. Your `truekeys.ini` and your key layout stay as they are.

## What you need

- CNF, set up and running
- truekeys installed in the game folder that CNF uses
- Game build 1.0.2.1

## Install

1. Close the game.
2. [Download the ZIP](https://github.com/nevardasilva/cnf-truekeys/archive/refs/heads/main.zip) and extract it.
3. Copy the folder `bin` into your CNF folder, where `launch.cmd` is. Windows merges it with the `bin` that is there.
4. Start CNF with `launch.cmd` as always.

**Remove:** delete `bin\avrt.dll`.

**One start without it:** set the environment variable `CNF_NO_TRUEKEYS=1`.

## With VISE

It uses another file name than the mod loaders (`xinput1_4.dll`), so [VISE](https://github.com/letilav0/VISE) can be installed beside it. `bin\plugins\vise-mnk.ini` turns off VISE's own keyboard and mouse plugin, which would get in truekeys' way. Without VISE the file does nothing.

## It doesn't work

Open `bin\truekeys-cnf.log`.

| Log | What to do |
|---|---|
| No log | `avrt.dll` is not beside `cnf.exe`, or the folder can't be written to. |
| `truekeys is not installed in the game's folder` | Install truekeys in the game folder CNF uses (the log names it). |
| `the DLL in the game folder is not truekeys` | Same: install truekeys again. |
| `the game's exe is not build 1.0.2.1` | Another game build. Not supported. |
| `truekeys started`, but keys are wrong or missing | Set `log = on` in `truekeys.ini` and look at truekeys' own log in the game folder. |

For an issue, add `truekeys-cnf.log`. It contains the path of your game folder.

## How it works

1. `cnf.exe` loads `avrt.dll` from its own folder first. Every call to it goes on to the real one in Windows.
2. The DLL checks the game's exe (time stamp and image size) and waits until CNF has mapped it.
3. It puts a jump on the game's entry point. That is the moment when CNF is done and no game code has run yet.
4. There it loads truekeys from the game folder, tells it where the game is, restores the entry point and lets the game start.

All of this happens in memory. No file of CNF, the game or truekeys is changed, and it uses no network.

## Limits

- Made for `cnf-ee424ca0e9`. A later CNF may need an update, or may not need this at all.
- Confirmed in game on one Windows 11 PC so far.
- The DLL is not signed, so Windows may warn you. You can build it yourself.

## Build

```sh
sh build.sh
```

## Credits

truekeys is by FiveNine and contributors, CNF by its own author. This project is not affiliated with either. Written with help from Claude.

Not affiliated with Rockstar Games or Take-Two. It contains no game files.

License: GPL-3.0-or-later
