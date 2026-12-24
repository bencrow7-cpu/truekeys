"""R36 reversible loader probe installer. Python 3.11+. No game files/input settings edited."""
import argparse
import hashlib
import json
import pathlib
import sys

DLL = "trukey_lmb_probe.dll"
MANIFEST = "trukey_lmb_probe.install.json"
LOG = "trukey_lmb_probe.log"

def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()

def family(root):
    # No fallback to bin or the game directory. No guessed config edits.
    if (root / "larp-launcher.exe").is_file() and (root / "lmb.toml").is_file():
        return "modern TOML (0.8-family layout)"
    if (root / "launcher.cmd").is_file() and (root / "options.ini").is_file():
        return "legacy INI (0.5–0.7-family layout)"
    raise ValueError("Unrecognized LMB layout; no changes made.")

def probe(root, source, action):
    root = root.resolve(strict=True)
    if not root.is_dir(): raise ValueError("Runner path is not a directory")
    layout = family(root)
    mods = root / "mods"
    if mods.exists() and (not mods.is_dir() or mods.resolve() != mods):
        raise ValueError("mods is not a normal runner subdirectory")
    target, manifest = mods / DLL, mods / MANIFEST
    if target.is_symlink() or manifest.is_symlink():
        raise ValueError("Refusing redirected probe or manifest")
    print(f"Detected: {layout}")
    print(f"Runner: {root}")
    print("Probe only: does not install TrueKeys controls or change runner settings.")
    if action == "check":
        print(f"Destination: {target}")
        print("No files changed.")
        return
    if action == "install":
        if not source.is_file(): raise ValueError("Compiled probe DLL missing from package")
        if target.exists() or manifest.exists():
            raise ValueError("Probe or manifest already exists; uninstall first or inspect existing file")
        data = source.read_bytes()
        if not data.startswith(b"MZ"): raise ValueError("Probe does not have a PE header")
        mods.mkdir(exist_ok=True)
        # Existing runner files are never overwritten.
        try:
            with target.open("xb") as f: f.write(data)
            receipt = {"schema": 1, "purpose": "R36 read-only loader probe", "file": DLL, "sha256": digest(target)}
            with manifest.open("x", encoding="utf-8") as f: json.dump(receipt, f, indent=2)
        except Exception:
            # Do not remove a file that may belong to someone else. Report incomplete installation.
            print("Installation incomplete; inspect the probe and manifest before retrying.", file=sys.stderr)
            raise
        print(f"Installed: {target}")
        print(f"Upload after launching: {mods / LOG}")
        if (mods / LOG).exists(): print("An older probe log exists. Verify its modification time after launching.")
    else:
        if not manifest.is_file() or not target.is_file():
            raise ValueError("Probe or install receipt missing; no files removed")
        receipt = json.loads(manifest.read_text(encoding="utf-8"))
        if receipt.get("schema") != 1 or receipt.get("file") != DLL or receipt.get("sha256") != digest(target):
            raise ValueError("Probe differs from its receipt; no files removed")
        target.unlink()
        manifest.unlink()
        print("Probe removed. Diagnostic log retained; runner settings untouched.")
    print("Other mods, game files, saves, and runner configuration unchanged.")

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("runner", type=pathlib.Path)
    g = p.add_mutually_exclusive_group()
    g.add_argument("--install-probe", action="store_true")
    g.add_argument("--uninstall-probe", action="store_true")
    a = p.parse_args()
    action = "install" if a.install_probe else "uninstall" if a.uninstall_probe else "check"
    if action != "check":
        print("Close the runner and game before installing/removing the probe.")
    probe(a.runner, pathlib.Path(__file__).resolve().with_name(DLL), action)

if __name__ == "__main__":
    try: main()
    except (OSError, ValueError) as exc:
        print(f"STOP: {exc}", file=sys.stderr); sys.exit(1)
