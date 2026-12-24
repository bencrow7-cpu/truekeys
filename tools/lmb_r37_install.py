"""R37 experimental LMB installer. Python 3.11+. Check by default; explicit install/uninstall."""
import argparse, codecs, hashlib, json, os, pathlib, sys, tempfile
from lmb_preflight import modern_profile, legacy_profile

DLL = "trukey_lmb_r37.dll"
FILES = (DLL, "truekeys.ini", "input_icons_truekeys.gfx")
RECEIPT = "trukey_lmb_r37.install.json"
BACKUP = "trukey_lmb_r37.settings.backup"
LEGACY = "trukey_lmb_legacy.flag"

def sha(data): return hashlib.sha256(data).hexdigest()

def normal(path):
    if path.is_symlink() or (path.exists() and path.resolve() != path):
        raise ValueError(f"Refusing redirected path: {path}")
    return path

def layout(root):
    if (root/"larp-launcher.exe").is_file() and (root/"lmb.toml").is_file():
        return "modern", normal(root/"lmb.toml"), modern_profile
    if (root/"launcher.cmd").is_file() and (root/"options.ini").is_file():
        return "legacy", normal(root/"env.ini"), legacy_profile
    raise ValueError("Unrecognized runner layout; no files changed")

def atomic_write(path, data):
    fd, name = tempfile.mkstemp(prefix=".trukey-r37-",dir=path.parent)
    try:
        with os.fdopen(fd,"wb") as f:
            f.write(data); f.flush(); os.fsync(f.fileno())
        os.replace(name,path)
    finally:
        if os.path.exists(name): os.unlink(name)

def exclusive(path,data):
    with path.open("xb") as f: f.write(data)

def profile(path,transform):
    raw = path.read_bytes() if path.exists() else b""
    bom=codecs.BOM_UTF8 if raw.startswith(codecs.BOM_UTF8) else b""
    return raw, bom+transform(raw[len(bom):].decode("utf-8")).encode("utf-8")

def package(src):
    expected = {}
    for line in (src/"SHA256SUMS.txt").read_text(encoding="utf-8-sig").splitlines():
        h, name=line.split(maxsplit=1); expected[name.strip()]=h.lower()
    data={n:(src/n).read_bytes() for n in FILES}
    if any(sha(v)!=expected.get(n) for n,v in data.items()): raise ValueError("Package checksum mismatch")
    if not data[DLL].startswith(b"MZ") or not data["input_icons_truekeys.gfx"].startswith((b"GFX",b"CFX",b"FWS")):
        raise ValueError("Missing valid compiled runtime or icon library")
    if not data["truekeys.ini"].startswith(b"# Trukey v1.5 Candidate R37:"): raise ValueError("Expected R37 shared configuration")
    return data

def run(root,src,action):
    root=root.resolve(strict=True)
    fam,cfg,transform=layout(root)
    mods=normal(root/"mods")
    if mods.exists() and not mods.is_dir(): raise ValueError("mods is not a directory")
    receipt=normal(mods/RECEIPT); backup=normal(mods/BACKUP)
    names=FILES+((LEGACY,) if fam=="legacy" else ())
    targets={n:normal(mods/n) for n in names}
    print(f"Detected {fam} runner layout: {root}")
    if action=="uninstall":
        record=json.loads(receipt.read_text(encoding="utf-8"))
        if record.get("schema")!=37 or record.get("settings")!=cfg.name or set(record.get("files",{}))!=set(names):
            raise ValueError("Invalid R37 receipt")
        if not cfg.is_file() or sha(cfg.read_bytes())!=record["after"]:
            raise ValueError("Runner settings changed since install; no files removed. Back up and restore manually.")
        if any(not p.is_file() or sha(p.read_bytes())!=record["files"][n] for n,p in targets.items()):
            raise ValueError("Installed file changed or missing; no files removed")
        original=backup.read_bytes()
        if sha(original)!=record["before"]: raise ValueError("Settings backup checksum mismatch")
        if record["existed"]: atomic_write(cfg,original)
        else: cfg.unlink()
        for p in targets.values(): p.unlink()
        receipt.unlink(); backup.unlink()
        print("R37 removed; original settings restored. Logs and unrelated mods retained.")
        return
    original, updated=profile(cfg,transform)
    print(f"Input profile: {'already matches' if original==updated else 'requires changes'}")
    print(f"Destination: {mods/DLL}")
    if action=="check":
        if receipt.is_file():
            print("R37 installation receipt present. Uninstall before reinstalling.")
        else:
            print("No R37 receipt found.")
        print("Dry run: no files changed."); return
    if any(p.exists() for p in (*targets.values(),receipt,backup,mods/LEGACY)):
        raise ValueError("Existing TrueKeys files or receipt; remove previous installation first")
    if mods.exists():
        competing=[p.name for p in mods.glob("*.dll") if any(k in p.name.lower() for k in ("truekey","trukey","native_controls","native-controls","nativecontrols","jf_pc"))]
        if competing: raise ValueError(f"Remove competing input mods/probe first: {', '.join(competing)}")
    data=package(src)
    if fam=="legacy": data[LEGACY]=b"legacy layout\n"
    existed=cfg.exists()
    mods.mkdir(exist_ok=True)
    made=[]; changed=False
    try:
        exclusive(backup,original); made.append(backup)
        for n,p in targets.items():
            exclusive(p,data[n]); made.append(p)
        if original!=updated or not existed:
            atomic_write(cfg,updated); changed=True
        record={"schema":37,"settings":cfg.name,"existed":existed,"before":sha(original),"after":sha(updated),"files":{n:sha(v) for n,v in data.items()}}
        exclusive(receipt,json.dumps(record,indent=2).encode()); made.append(receipt)
    except Exception:
        if changed:
            if existed: atomic_write(cfg,original)
            else: cfg.unlink()
        for p in reversed(made): p.unlink()
        raise
    print("R37 installed. Runner input profile prepared; original settings backed up.")
    print("Launch normally, then upload mods/trukey_lmb_r37.log and any truekeys-run*.log.")
    print("Experimental loader: if it refuses activation or launch fails, uninstall before continuing.")

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument("runner",type=pathlib.Path)
    g=p.add_mutually_exclusive_group();g.add_argument("--install",action="store_true");g.add_argument("--uninstall",action="store_true")
    a=p.parse_args()
    if a.install or a.uninstall: print("Game and runner must be fully closed before proceeding.")
    run(a.runner,pathlib.Path(sys.executable if getattr(sys,"frozen",False) else __file__).resolve().parent,"install" if a.install else "uninstall" if a.uninstall else "check")
if __name__=="__main__":
    try: main()
    except (OSError,ValueError,KeyError) as e:
        print(f"STOP: {e}",file=sys.stderr);sys.exit(1)
