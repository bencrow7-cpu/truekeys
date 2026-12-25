"""Prepare LMB for the single game-directory TrueKeys runtime. No DLL installed into mods."""
import argparse, json, pathlib, re, sys, tomllib, codecs
from lmb_r37_install import (layout, normal, sha, atomic_write, exclusive, profile,
                             FILES, DLL, RECEIPT, BACKUP, LEGACY)
from lmb_preflight import modern_profile

STATE = "trukey-r39-runner-backup"
PREVIOUS_STATE = "trukey-r38-runner-backup"
RECORD = "receipt.json"

def modern_shared(text):
    text = modern_profile(text)
    data = tomllib.loads(text)
    controls = data.get("controls", {})
    if not isinstance(controls, dict): raise ValueError("Unrecognized controls table")
    lines = text.splitlines(keepends=True)
    active = False
    changed = set()
    for i, line in enumerate(lines):
        if line.lstrip().startswith("["):
            active = bool(re.fullmatch(r"\s*\[controls\]\s*(?:#.*)?",line.rstrip("\r\n")))
        if active:
            m = re.fullmatch(r"(\s*(kbm_enabled|keyboard_driving)\s*=\s*)(true|false)(\s*(?:#[^\r\n]*)?)(\r?\n)?", line)
            if m:
                lines[i] = m[1]+"false"+m[4]+(m[5] or "")
                changed.add(m[2])
    expected = dict(data)
    expected["controls"] = dict(controls)
    for k in ("kbm_enabled", "keyboard_driving"):
        if k in controls:
            if type(controls[k]) is not bool or k not in changed:
                raise ValueError("Nonstandard native keyboard setting; no changes")
            expected["controls"][k] = False
    if "controls" not in data: expected.pop("controls")
    result="".join(lines)
    if tomllib.loads(result)!=expected: raise ValueError("Unexpected TOML change")
    return result

def run(root, game, action):
    root=root.resolve(strict=True); game=game.resolve(strict=True)
    if root==game: raise ValueError("Runner and game folders must be distinct")
    fam,cfg,transform=layout(root)
    transform=modern_shared if fam=="modern" else transform
    mods=normal(root/"mods")
    # Each changed-profile application gets a new numbered backup, never overwriting a prior one.
    revisions = []
    for item in root.glob(STATE+"*"):
        match = re.fullmatch(re.escape(STATE)+r"(?:-([1-9][0-9]*))?", item.name)
        if match:
            if not normal(item).is_dir(): raise ValueError("Invalid R39 backup path")
            revisions.append((int(match[1] or 0),item))
    revisions.sort()
    state=normal(revisions[-1][1] if revisions else root/STATE)
    receipt=normal(state/RECORD)
    if fam=="modern":
        data=tomllib.loads(cfg.read_text(encoding="utf-8-sig"))
        configured=data.get("meta",{}).get("game_dir")
        if configured and pathlib.Path(configured).resolve()!=game:
            raise ValueError("Selected game folder differs from LMB game_dir")
    before,updated=profile(cfg,transform)
    print(f"Detected {fam} layout. Shared game folder: {game}")
    if action=="restore":
        r=json.loads(receipt.read_text(encoding="utf-8"))
        if r["schema"]!=39 or r["settings"]!=cfg.name or sha(before)!=r["after"]:
            raise ValueError("Settings have changed; restore manually from the backup")
        original=normal(state/"settings.original").read_bytes()
        if sha(original)!=r["before"]: raise ValueError("Backup checksum mismatch")
        if r["existed"]: atomic_write(cfg,original)
        else: cfg.unlink()
        receipt.unlink()
        print("Pre-R39 runner settings restored; shared game DLL untouched. Earlier backups retained.")
        return
    prior38=normal(root/PREVIOUS_STATE)
    if prior38.exists():
        if not prior38.is_dir(): raise ValueError("Invalid R38 backup directory")
        prior_receipt=normal(prior38/RECORD)
        if prior_receipt.is_file():
            r=json.loads(prior_receipt.read_text(encoding="utf-8"))
            if r.get("schema")!=38 or r.get("settings")!=cfg.name:
                raise ValueError("Invalid R38 receipt; inspect prior backup")
            if sha(normal(prior38/"settings.original").read_bytes())!=r["before"]:
                raise ValueError("R38 backup checksum mismatch")
            print("R38 receipt and backup verified; they stay untouched.")
            if sha(before)!=r["after"]:
                print("R38 settings changed since installation; preserving the current settings.")
        else:
            print("R38 backup without active receipt retained, untouched.")
    # Always archive the current settings, not the stale pre-R37 or pre-R38 values.
    original=before; existed=cfg.exists(); current_existed=existed
    archive={}
    old=normal(mods/RECEIPT)
    if old.exists():
        r=json.loads(old.read_text(encoding="utf-8"))
        names=FILES+((LEGACY,) if fam=="legacy" else ())
        if r.get("schema")!=37 or r.get("settings")!=cfg.name or set(r.get("files",{}))!=set(names):
            raise ValueError("Invalid R37 receipt")
        if sha(before)!=r["after"]:
            print("R37 settings changed since installation; preserving the current settings.")
        for name in names:
            p=normal(mods/name); b=p.read_bytes()
            if sha(b)!=r["files"][name]: raise ValueError("R37 file changed: "+name)
            archive[name]=b
        pristine=normal(mods/BACKUP).read_bytes()
        if sha(pristine)!=r["before"]: raise ValueError("R37 original settings checksum mismatch")
        archive[RECEIPT]=old.read_bytes(); archive[BACKUP]=pristine
    elif (mods/DLL).exists() or (mods/BACKUP).exists():
        raise ValueError("Unverified R37 files without receipt; no files removed")
    if mods.exists():
        competing=[p.name for p in mods.glob("*.dll") if any(k in p.name.lower() for k in ("truekey","trukey","native_controls","native-controls","nativecontrols","jf_pc")) and p.name not in archive]
        if competing: raise ValueError("Competing input mods: "+", ".join(competing))
    if revisions:
        if receipt.is_file():
            r=json.loads(receipt.read_text(encoding="utf-8"))
            if r.get("schema")!=39 or r.get("settings")!=cfg.name:
                raise ValueError("Invalid R39 receipt")
            if sha(normal(state/"settings.original").read_bytes())!=r["before"]:
                raise ValueError("R39 backup checksum mismatch")
            if before==updated and not archive:
                print("R39 input profile already prepared; current settings and backups retained.")
                return
        state=normal(root/(STATE+"-"+str(revisions[-1][0]+1)))
        receipt=normal(state/RECORD)
        print("A new R39 backup revision will preserve your latest settings.")
    print("R37 migration: "+("verified and ready to archive" if archive else "not needed"))
    print("Runner profile: "+("already matches" if before==updated else "requires changes"))
    if action=="check": print("Dry run only; no files changed."); return
    state.mkdir()
    removed=[]; written=[]; changed=False
    try:
        exclusive(state/"settings.original",original); written.append(state/"settings.original")
        for name,b in archive.items():
            p=state/("r37-"+name); exclusive(p,b); written.append(p)
        for name in archive:
            (mods/name).unlink(); removed.append(name)
        if before!=updated or not cfg.exists():
            atomic_write(cfg,updated); changed=True
        record={"schema":39,"settings":cfg.name,"before":sha(original),"after":sha(updated),"existed":existed}
        exclusive(receipt,json.dumps(record,indent=2).encode()); written.append(receipt)
    except Exception:
        if changed:
            if current_existed: atomic_write(cfg,before)
            else: cfg.unlink()
        for name in removed: exclusive(mods/name,archive[name])
        for p in reversed(written): p.unlink()
        state.rmdir()
        raise
    print(f"Shared runner profile prepared. Current settings backed up at {state}. Earlier backups and unrelated mods untouched.")
    print("Start either runner normally, never both at once. Shared runtime and INI stay installed.")

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("runner",type=pathlib.Path); p.add_argument("game",type=pathlib.Path)
    g=p.add_mutually_exclusive_group(); g.add_argument("--install",action="store_true");g.add_argument("--restore",action="store_true")
    a=p.parse_args();run(a.runner,a.game,"install" if a.install else "restore" if a.restore else "check")
if __name__=="__main__":
    try: main()
    except (OSError,ValueError,KeyError) as e:
        print(f"STOP: {e}",file=sys.stderr);sys.exit(1)
