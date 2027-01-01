# CNF Owned Add-on Patch (AVRT.dll proxy)

Unlocks owned digital add-ons (by default **Ultimate Edition Upgrade** `9PN4LLBR8RCH` and **Vice City Pack / Vintage Vice City Pack** `9PLVSSH8849X`) in the **CNF C++ port** for GTA VI (`game_scarlett_master.exe`, title build 1.0.2.1).

It is a tiny unsigned proxy DLL placed in CNF's `bin\` folder under the name **`AVRT.dll`**. It does **not** modify `cnf.exe` on disk, does not touch game files, does not connect to any online store, and does not install services or startup entries.

## Supported binary

Written and tested against CNF build commit **`ee424ca0e9`**:

- `cnf.exe` size: **31,301,120 bytes**
- `cnf.exe` SHA-256: **`d12f1ea0795b69fc1db42f09c72f811963d143d10fc91fa756f1781616b7588a`**

On startup the DLL checks exact prologue machine-code bytes at the hook targets before writing anything. If `cnf.exe` was updated or replaced by a different build, it logs a mismatch line to `logs\cnf-owned-addon.log` and **refuses to hook** instead of patching the wrong addresses.

## Principle / How it works

### 1. Why stock CNF does not unlock the packs

In the Xbox GDK runtime model, these two add-ons are **Store durable entitlements** (licence checks keyed by 12-character Store IDs), not separately downloadable map packs. Their data already ships in the base game files; the game unlocks them when the platform reports a valid licence for their Store IDs.

CNF implements `XGameRuntime` HLE itself, and registers its store interfaces lazily through an internal method-table factory function (RVA `0x488530`). In stock CNF (`ee424ca0e9`):

- **`XStore durables`** interface (IID `2d42fea5-e71d-4b76-97cd-c50afbb3ae5d`, label `"XStore durables interface"`, 73 slots `0..72`):
  - Slot **71** (`0x47`, vtable offset `0x238`, `license_for_durables_async`, fn RVA `0x3fd050`) submits an async operation that completes with **`E_GAMESTORE_NETWORK_ERROR` (`0x89245301`)** (work callback RVA `0x3fd3c0` logs `"XStore: the store service is offline..."`).
  - Slot **72** (`0x48`, vtable offset `0x240`, `license_result`, fn RVA `0x3fd080`) writes `0` to `*out` and returns that failure HRESULT.
- **Main `XStore`** interface (IID `b09d803c-2414-4a05-82c6-66dfdc9e9a44`, label `"XStore interface"`, 76 slots `0..75`):
  - Slot **22** (`0x16`, vtable offset `0xb0`, `is_license_valid`, fn RVA `0x1f5bc0`) is `xor al, al; ret` — **always returns `false`**.
  - Slot **68** (`0x44`, vtable offset `0x220`, licence-lost notification registration / `when_lost`, fn RVA `0x3fd300`) is an unimplemented stub returning **`E_INVALIDARG` (`0x80070057`)**.
  - Slot **69** (`0x45`, vtable offset `0x228`, unregister / `no_longer`) returns `false`.

### 2. The four-step check in the game's result callback

Disassembling the title's own licence result callback (function at title RVA `0x2929b0`, around `0x1429299b0`) shows that the game only records a durable add-on as owned (state byte `2`) when **all four steps succeed**:

1. `license_result` (slot 72 on `XStore durables`) returns `>= 0` and a non-null handle;
2. `is_license_valid` (slot 22 on main `XStore`) returns `true` for that handle;
3. `when_lost` (slot 68 on main `XStore`, offset `0x220`) returns **`>= 0`** (`S_OK`) — registering for licence-loss notifications;
4. The game then keeps the licence open (it does not immediately unregister/close it).

This is why only patching `is_license_valid` is **not enough**: in the first version of this plugin, steps 1–2 passed (`is_license_valid -> true`) but stock CNF's slot 68 returned negative `E_INVALIDARG`, sending the game straight into its failure branch. This mirrors how Tequila (`LARP_OWNED` / `title::when_lost`) implements these interfaces.

### 3. What the DLL patches

- It loads automatically as **`AVRT.dll`** from `bin\` because `AVRT.dll` is in `cnf.exe`'s static import table and is **not** on this machine's Windows `KnownDLLs` list, so Windows searches the application directory (`bin\`) first. It is a separate name from `winmm.dll` (MFG Unlocker) and `SDL3.dll` (pad mods), so it coexists with them.
- All 20 `AVRT` exports (ordinals 1–20, generated into a `.def` by `build.rs`) are thin assembly trampolines that forward to the real `C:\Windows\System32\AVRT.dll` via function pointers, so multimedia thread scheduling behaves normally.
- In `DllMain` it resolves the system `AVRT.dll` pointers and starts a short bootstrap thread that installs **one hook** on CNF's method-table factory (`base + 0x488530`, 13-byte prologue verified and preserved in an executable trampoline). No `cnf.exe` code bytes are changed persistently and nothing on disk is patched.
- Inside the factory hook, it calls the original factory first, then replaces pointers in the **newly allocated (writable) tables** only:
  - On `"XStore durables interface"` (`count == 73`):
    - `table[71]` -> `hook_durable_async`
    - `table[72]` -> `hook_license_result`
    - Saves the original slot 71 function so IDs **not** in the owned list still go through stock CNF's offline behaviour.
  - On `"XStore interface"` (`count == 76`):
    - `table[22]` -> `hook_is_license_valid` (returns `true` only for our sentinel handle)
    - `table[68]` -> `hook_when_lost` (writes a unique non-zero `u64` registration token to `out_reg` and returns `S_OK` `0`)
    - `table[69]` -> `hook_no_longer` (returns `true`)

  Main `XStore` slots **20/21** also point to CNF's shared `0x3fd050`/`0x3fd080` offline functions. Because this plugin swaps **table slot pointers per interface** rather than detouring shared function bodies, slots 20/21 on main `XStore` (package licences) and slots 28/29 (base game licence) are left untouched.

- For owned IDs, `hook_durable_async` reuses **CNF's own async machinery** so `XAsyncGetStatus` / caller polling work identically to stock async calls:
  - Calls CNF's async submit function (RVA `0x413ee0`) with a custom two-step worker callback modelled on CNF's own success callbacks:
    - step `0` -> CNF step-advance helper RVA `0x414860` (`block, 0`);
    - step `1` -> CNF async-complete helper RVA `0x414490` (`block, 0 /* S_OK */, 0 /* no buffer payload */`).
  - `hook_license_result` queries CNF's status helper RVA `0x414770` (`block, false`). When status is `0` (`S_OK`), it returns the address of a static sentinel byte as the opaque licence handle and returns `S_OK`. Stock `close` is a no-op, so this static handle never needs freeing.

## Building

Prerequisites:

- Windows 11 x64 with a Rust MSVC toolchain supporting target `x86_64-pc-windows-msvc` (pinned to `1.98.1` by default in `build.cmd`, overridable via environment variable).
- Zero third-party crates are used (`Cargo.toml` has no dependencies), so `--offline` builds work once the Rust toolchain is installed.

Build options:

- **One-click build script**: double-click `build.cmd` (or run it in `cmd`).
  - It runs `cargo build --release --locked --offline --target x86_64-pc-windows-msvc` with `RUSTUP_TOOLCHAIN` defaulting to `1.98.1`.
  - It then copies the output to **`dist\AVRT.dll`**, ready to drop into CNF.
- **Manual Cargo command**:
  ```cmd
  set RUSTUP_TOOLCHAIN=1.98.1
  cargo build --release --locked --offline --target x86_64-pc-windows-msvc
  ```
  Raw Cargo output is `target\x86_64-pc-windows-msvc\release\cnf_owned_addon.dll` — rename it to `AVRT.dll` when placing it in `bin\`.

### Role of `build.rs` (Cargo build script)

`build.rs` is **Cargo's build script**, not a standalone batch file. It writes `avrt_exports.def` into Cargo's `OUT_DIR` and passes `/def:...` to the MSVC linker so the DLL exports all 20 `AVRT` functions under their exact names and ordinal numbers (`1` to `20`). Without it, the linker would not export the assembly trampolines from the cdylib.

### Building a redistributable release zip

Run `release.cmd` (one-click wrapper) or `powershell -ExecutionPolicy Bypass -File release.ps1`. The package name is derived from the current git tag: it uses the tag pointing at `HEAD` (`git describe --tags --exact-match HEAD`), or `git describe --tags` for commits after a tag, or falls back to `Cargo.toml` version if no tag exists. It stages `release\CNF-Owned-Addon-<tag>-cnf-ee424ca0e9-win64\` and produces a zip of the same name containing:

- `AVRT.dll` (already renamed from `cnf_owned_addon.dll`, ready to drop into `<CNF>\bin\`)
- `USAGE.txt` (pure ASCII English instructions without BOM, explicitly stating the supported CNF commit ID `ee424ca0e9`, the expected `cnf.exe` SHA-256 and size, install/uninstall/verification steps, and the `AVRT.dll` checksum)
- `LICENSE` (GPL-3.0 full text)
- `SHA256SUMS.txt` (SHA-256 of `AVRT.dll`)

Optional parameters (pass to `release.ps1` or `release.cmd`):
- `-SkipBuild`: package the already-built DLL under `target\` without running Cargo again.
- `-CnfDir <path>`: verify that a local CNF folder's `bin\cnf.exe` matches the expected SHA-256 and size before packaging (aborts packaging on mismatch).
- `-OutputDir <path>`: change the output directory (default `.\release\`).
- `-Tag <tag>`: explicitly override the package tag (useful for CI or building from an untagged commit).

## Usage

1. Close CNF / the game completely.
2. Copy **`dist\AVRT.dll`** (or `bin\AVRT.dll` from the ready deployment) into your CNF folder at **`<CNF>\bin\AVRT.dll`**, next to `cnf.exe`.
   - Keep the filename exactly `AVRT.dll`.
3. Start the game normally via CNF's `launch.cmd` (or however you normally launch `cnf.exe`). No special command-line arguments are required.
4. Both IDs below are enabled **by default**:
   - `9PN4LLBR8RCH` — Ultimate Edition Upgrade
   - `9PLVSSH8849X` — Vice City Pack (Vintage Vice City Pack)

### Optional: custom add-on Store ID list

Set environment variable **`CNF_OWNED`** (comma-separated Store IDs) before starting CNF to override the default list. Matching is case-insensitive and tolerates a `/...` SKU suffix (e.g. both `9PN4LLBR8RCH` and `9PN4LLBR8RCH/0010` match `9PN4LLBR8RCH`). Any Store ID asked by the game that is **not** in `CNF_OWNED` is forwarded to CNF's original offline handler.

### Checking that it is active

Open `<CNF>\logs\cnf-owned-addon.log`. A working run contains lines like:

```text
make_vtable hook installed OK on attempt 1
patched main XStore vtable slots 22, 68 (when_lost), 69 (no_longer)
patched XStore durables vtable slots 71 and 72
GRANTED owned addon "9PN4LLBR8RCH" ...
license_result -> S_OK ...
is_license_valid(...) -> true
when_lost(...) -> S_OK reg_token=...
```

## Uninstalling

Close the game and **delete `<CNF>\bin\AVRT.dll`** (only that file). Nothing else needs to be removed or restored.

## Warnings / limitations

- **Offline, no-anti-cheat use only.** This is a runtime hook inside the game process; never use it where an online anti-cheat or service entitlement check applies.
- The log file `logs\cnf-owned-addon.log` is appended to across runs and is informational only; you can delete it at any time.
- `run_live_test.py` in this repository is the automated smoke-test script used during development. It launches `cnf.exe` with `-skipToIIS`, waits for the entitlement chain, and closes the window. It is optional and not needed for normal use.

## License

This project is free software licensed under the **GNU General Public License v3.0 or later** (**GPL-3.0-or-later**).

The full license text is included in the [`LICENSE`](LICENSE) file in this repository. Source files carry the SPDX identifier `GPL-3.0-or-later`.

This program is distributed in the hope that it will be useful, but **WITHOUT ANY WARRANTY**; without even the implied warranty of **MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE**. See the GNU General Public License for more details.

Third-party components are not bundled: `AVRT.dll` at runtime loads the Microsoft system copy from `C:\Windows\System32\AVRT.dll`, and the add-on runtime interface belongs to CNF (under its own license). This project contains no game files, Microsoft DLLs, Intel DLLs, or CNF binaries.
