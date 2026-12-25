"""Read-only on-disk input ownership inventory; never disables or deletes third-party mods."""
import pathlib, os, re

MAPPER_PARTS=("truekey","trukey","native_controls","native-controls","nativecontrols","jf_pc")
VISE_MNK={"vise-mnk.asi","vise-mnk.dll","vise_mnk.asi","vise_mnk.dll"}

def read_enabled(path):
    """Return off/on/unknown. Read only the last enabled line; never dump settings."""
    try:
        text=path.read_text(encoding="utf-8-sig")
    except (OSError,UnicodeError):
        return "unknown"
    values=[]
    for line in text.splitlines():
        code=re.split(r"[#;]",line,maxsplit=1)[0]
        m=re.fullmatch(r"\s*enabled\s*=\s*(.*?)\s*",code,re.I)
        if m: values.append(m[1].lower())
    if not values: return "unknown"
    if values[-1] in {"0","false","no","off"}: return "off"
    if values[-1] in {"1","true","yes","on"}: return "on"
    return "unknown"

def inventory(game, runner=None, vodka_exe=None, permitted=()):
    """Scan only selected roots and direct mods/plugins directories."""
    game=game.resolve(strict=True)
    roots=[("game",game)]
    if runner is not None: roots.append(("LMB",runner.resolve(strict=True)))
    if vodka_exe is not None:
        exe=vodka_exe.resolve(strict=True)
        if not exe.is_file() or exe.suffix.lower()!=".exe": raise ValueError("Select the VODKA executable actually used to launch")
        roots.append(("VODKA executable folder",exe.parent))
    permitted={p.resolve() for p in permitted}
    seen=set(); conflicts=[]; bridges=[]; vise_core=False
    for label,root in roots:
        print(f"Input inventory: {label}: {root}")
        for folder in (root,root/"mods",root/"plugins",root/"mods"/"plugins"):
            if not folder.is_dir(): continue
            resolved=folder.resolve()
            if resolved in seen: continue
            seen.add(resolved)
            for p in sorted(folder.iterdir(),key=lambda p:p.name.lower()):
                name=p.name.lower()
                if not p.is_file() or p.suffix.lower() not in (".dll",".asi"): continue
                if p.resolve() in permitted: continue
                if name in VISE_MNK:
                    # VISE documents plugins/vise-mnk.ini first, then root fallback.
                    candidates=(root/"plugins"/"vise-mnk.ini",root/"vise-mnk.ini")
                    cfg=next((c for c in candidates if c.is_file()),None)
                    mode=read_enabled(cfg) if cfg else "unknown"
                    bridges.append((p,mode))
                elif name=="native_input.dll" or any(k in name for k in MAPPER_PARTS):
                    conflicts.append(p)
                elif name.startswith("vise") or name=="xinput1_4.dll":
                    # The proxy alone does not prove VISE, so identify only known VISE filenames.
                    if name.startswith("vise"): vise_core=True
    if vise_core: print("VISE components detected; core/mod framework is not treated as a competing mapper.")
    for p,mode in bridges:
        print(f"VISE optional mouse/keyboard bridge: {p}; enabled={mode}. Review VISE runtime status if input conflicts occur; no changes made.")
    print("Inventory is limited to selected roots and direct mods/plugins folders; file presence is not proof of loaded modules.")
    # Candidate locations, never claim a specific file is active without runner evidence.
    candidates=[("shared game default",game/"bindings.ini")]
    if vodka_exe is not None: candidates.append(("beside selected VODKA executable",exe.parent/"bindings.ini"))
    env=os.environ.get("LARP_MNK_BINDINGS")
    if env:
        path=pathlib.Path(env)
        if path.is_absolute(): candidates.append(("inherited environment hint (not live runner)",path))
    seen_paths=set()
    for label,path in candidates:
        resolved=path.resolve()
        if resolved in seen_paths: continue
        seen_paths.add(resolved)
        print(f"VODKA bindings candidate ({label}): {path}; "+(f"Enabled={read_enabled(path)}" if path.is_file() else "not found"))
    print("Only the game default is prepared by the installer; external candidates are read-only. Actual launch-time path remains governed by the existing runtime.")
    if conflicts:
        raise ValueError("Competing input mod(s) found; verify or disable independently before installing: "+", ".join(str(p) for p in conflicts))
    print("No recognized competing native mapper found in selected locations.")
