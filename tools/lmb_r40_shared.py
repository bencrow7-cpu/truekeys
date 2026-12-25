"""Prepare LMB for the single game-directory TrueKeys runtime. No DLL installed into mods."""
import argparse, json, pathlib, re, sys, tomllib, codecs, stat, tempfile
from lmb_r37_install import (layout, normal, sha, atomic_write, exclusive, profile,
                             FILES, DLL, RECEIPT, BACKUP, LEGACY)
from lmb_preflight import modern_profile
from input_ownership_r40 import inventory

STATE = "trukey-r40-runner-backup"
PREVIOUS_STATES = ((38,"trukey-r38-runner-backup"),(39,"trukey-r39-runner-backup"))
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

def _plain(path, directory=False):
    """Refuse links, junctions, special files and redirected paths."""
    normal(path)
    info = path.lstat()
    if (getattr(info, "st_file_attributes", 0) & getattr(stat, "FILE_ATTRIBUTE_REPARSE_POINT", 0x400)
            or not (stat.S_ISDIR(info.st_mode) if directory else stat.S_ISREG(info.st_mode))):
        raise ValueError(f"Not an ordinary {'directory' if directory else 'file'}: {path.name}")
    return path

def _snapshot(directory, schema, cfg_name):
    _plain(directory, True)
    receipt = _plain(directory/RECORD).read_bytes()
    record = json.loads(receipt)
    original = _plain(directory/"settings.original").read_bytes()
    if (not isinstance(record, dict) or record.get("schema") != schema or record.get("settings") != cfg_name
            or type(record.get("existed")) is not bool or sha(original) != record.get("before")
            or not isinstance(record.get("after"), str)
            or not re.fullmatch(r"[0-9a-f]{64}", record["after"])):
        raise ValueError("Receipt or settings checksum not verified")
    return record, receipt, original

def cleanup_backups(root, game):
    """Explicitly prune verified superseded installation snapshots only.
    Always protect the latest usable R40 restore point and legacy native archives.
    Never change active settings, game files, profiles or unrecognized backup contents.
    """
    root = root.resolve(strict=True); game = game.resolve(strict=True)
    if root == game: raise ValueError("Runner and game folders must be distinct")
    fam, cfg, _ = layout(root)
    if fam == "modern":
        configured = tomllib.loads(cfg.read_text(encoding="utf-8-sig")).get("meta", {}).get("game_dir")
        if configured and pathlib.Path(configured).resolve() != game:
            raise ValueError("Selected game folder differs from LMB game_dir")
    current = _plain(cfg).read_bytes()
    candidates = []
    for schema, prefix in (*PREVIOUS_STATES, (40, STATE)):
        for item in root.iterdir():
            match = re.fullmatch(re.escape(prefix)+r"(?:-([1-9][0-9]*))?", item.name)
            if match: candidates.append((schema, int(match[1] or 0), item))
    latest = max((x for x in candidates if x[0] == 40), default=None)
    if latest is None: raise ValueError("No current restore point; no backups removed")
    current_record, _, _ = _snapshot(latest[2], 40, cfg.name)
    if sha(current) != current_record["after"]:
        raise ValueError("Active settings changed since the latest restore point; no backups removed")
    removed = 0
    for schema, _, path in sorted(candidates):
        if path == latest[2]: continue
        try:
            _plain(path, True)
            # Native archives, unknown extras, missing receipts and links are never deleted.
            if {p.name for p in path.iterdir()} != {RECORD, "settings.original"}:
                raise ValueError("Legacy archive, unverified or additional contents")
            _, receipt, original = _snapshot(path, schema, cfg.name)
            if _plain(cfg).read_bytes() != current:
                raise ValueError("Active settings changed")
            # Move verified snapshot to a unique staging directory on the same volume,
            # so a partial filesystem failure cannot obstruct normal legacy preflight.
            stage = pathlib.Path(tempfile.mkdtemp(prefix=".trukey-cleanup-", dir=root))
            target = stage/path.name
            try:
                path.rename(target)
                if ({p.name for p in target.iterdir()} != {RECORD, "settings.original"}
                    or _plain(target/RECORD).read_bytes() != receipt
                    or _plain(target/"settings.original").read_bytes() != original):
                    target.rename(path)
                    raise ValueError("Snapshot changed before cleanup")
                (target/RECORD).unlink()
                (target/"settings.original").unlink()
                target.rmdir()
                removed += 1
                print(f"Removed obsolete installation backup: {path.name}")
            finally:
                if not any(stage.iterdir()): stage.rmdir()
        except (OSError, ValueError, KeyError, TypeError) as e:
            print(f"Skipped {path.name}: {e}")
    print(f"Removed {removed} obsolete installation backup folder(s). Latest restore point, native archives and other files retained.")

def run(root, game, action, vodka_exe=None):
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
            if not normal(item).is_dir(): raise ValueError("Invalid R40 backup path")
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
        if r["schema"]!=40 or r["settings"]!=cfg.name or sha(before)!=r["after"]:
            raise ValueError("Settings have changed; restore manually from the backup")
        original=normal(state/"settings.original").read_bytes()
        if sha(original)!=r["before"]: raise ValueError("Backup checksum mismatch")
        if r["existed"]: atomic_write(cfg,original)
        else: cfg.unlink()
        receipt.unlink()
        print("Previous runner settings restored; shared game DLL untouched.")
        return
    for version, prefix in PREVIOUS_STATES:
        earlier=[]
        for item in root.glob(prefix+"*"):
            match=re.fullmatch(re.escape(prefix)+r"(?:-([1-9][0-9]*))?",item.name)
            if match:
                if not normal(item).is_dir(): raise ValueError(f"Invalid R{version} backup directory")
                earlier.append(item)
        for prior in earlier:
            prior_receipt=normal(prior/RECORD)
            if prior_receipt.is_file():
                r=json.loads(prior_receipt.read_text(encoding="utf-8"))
                if r.get("schema")!=version or r.get("settings")!=cfg.name:
                    raise ValueError(f"Invalid R{version} receipt")
                if sha(normal(prior/"settings.original").read_bytes())!=r["before"]:
                    raise ValueError(f"R{version} backup checksum mismatch")
                print(f"Legacy backup verified: {prior.name}")
                if sha(before)!=r["after"]:
                    print("Settings changed since the legacy installation; preserving current settings.")
            else:
                print(f"Legacy backup without active receipt retained: {prior.name}")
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
    inventory(game,root,vodka_exe,permitted=[mods/name for name in archive])
    if revisions:
        if receipt.is_file():
            r=json.loads(receipt.read_text(encoding="utf-8"))
            if r.get("schema")!=40 or r.get("settings")!=cfg.name:
                raise ValueError("Invalid R40 receipt")
            if sha(normal(state/"settings.original").read_bytes())!=r["before"]:
                raise ValueError("R40 backup checksum mismatch")
            if before==updated and not archive:
                print("Shared input profile already prepared; current settings and backups retained.")
                return
        state=normal(root/(STATE+"-"+str(revisions[-1][0]+1)))
        receipt=normal(state/RECORD)
        print("A new restore point will preserve your latest settings.")
    if archive: print("Verified legacy native files will be archived.")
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
        record={"schema":40,"settings":cfg.name,"before":sha(original),"after":sha(updated),"existed":existed}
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
    p.add_argument("runner",type=pathlib.Path,help="LMB directory, or shared game directory for --game-only")
    p.add_argument("game",type=pathlib.Path,nargs="?")
    p.add_argument("--vodka-exe",type=pathlib.Path)
    g=p.add_mutually_exclusive_group(); g.add_argument("--install",action="store_true");g.add_argument("--restore",action="store_true");g.add_argument("--game-only",action="store_true");g.add_argument("--cleanup-backups",action="store_true")
    a=p.parse_args()
    if a.game_only:
        if a.game is not None: p.error("--game-only accepts just the game folder")
        inventory(a.runner,vodka_exe=a.vodka_exe)
        print("Dry run only; no files changed.")
        return
    if a.game is None: p.error("shared game directory required")
    if a.cleanup_backups:
        cleanup_backups(a.runner,a.game)
        return
    run(a.runner,a.game,"install" if a.install else "restore" if a.restore else "check",a.vodka_exe)
if __name__=="__main__":
    try: main()
    except (OSError,ValueError,KeyError) as e:
        print(f"STOP: {e}",file=sys.stderr);sys.exit(1)
