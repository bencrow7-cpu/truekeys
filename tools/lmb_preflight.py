"""Inspect or explicitly prepare Larp-more-better for a single external input owner.

This does NOT install TrueKeys or validate its loader. Close the runner before
--apply. It never copies a DLL, touches saves or game files, or edits bindings.ini.
Requires Python 3.11+ (tomllib).
"""
import argparse
import codecs
import pathlib
import re
import sys
import tomllib

MODERN = {"LARP_CONTROLS": "pad", "LARP_MAP_MOUSE": 0,
          "LARP_MOUSE_CAMERA": "off", "LARP_PROMPTS": "xbox",
          "LARP_VEHICLE_AUTO_CENTER": "on"}
LEGACY = {k: str(v) for k, v in MODERN.items() if k != "LARP_MOUSE_CAMERA"}

def render(v):
    return f'"{v}"' if isinstance(v, str) else str(v)

def modern_profile(text):
    """Preserve unrelated lines. Validate TOML before and after; refuse complex overrides."""
    data = tomllib.loads(text)
    old = data.get("overrides", {})
    if not isinstance(old, dict):
        raise ValueError("overrides is not a table")
    if all(type(old.get(k)) is type(v) and old.get(k) == v for k, v in MODERN.items()):
        return text
    eol = "\r\n" if "\r\n" in text else "\n"
    lines = text.splitlines(keepends=True)
    headers = [i for i, line in enumerate(lines) if re.fullmatch(r"\s*\[overrides\]\s*(?:#.*)?(?:\r?\n)?", line)]
    if "overrides" in data and len(headers) != 1:
        raise ValueError("nonstandard overrides table; edit manually")
    if not headers:
        return text + ("" if not text or text.endswith("\n") else eol) + eol + "[overrides]" + eol + "".join(f"{k} = {render(v)}{eol}" for k,v in MODERN.items())
    start = headers[0]+1
    end = next((i for i in range(start, len(lines)) if lines[i].lstrip().startswith("[")),len(lines))
    found = set()
    for i in range(start,end):
        m=re.match(r"\s*([A-Z_]+)\s*=",lines[i])
        if m and m.group(1) in MODERN:
            k=m.group(1)
            if k in found: raise ValueError("duplicate override")
            if not re.fullmatch(r'\s*'+k+r'\s*=\s*(?:"[^"\r\n]*"|\d+)\s*(?:#.*)?(?:\r?\n)?',lines[i]):
                raise ValueError("complex override; edit manually")
            found.add(k)
            if type(old.get(k)) is not type(MODERN[k]) or old.get(k)!=MODERN[k]:
                lines[i]=f"{k} = {render(MODERN[k])}{eol}"
    if any(k in old and k not in found for k in MODERN):
        raise ValueError("quoted or dotted override; edit manually")
    if end and not lines[end-1].endswith("\n"): lines[end-1]+=eol
    lines[end:end]=[f"{k} = {render(v)}{eol}" for k,v in MODERN.items() if k not in found]
    out="".join(lines)
    parsed=tomllib.loads(out)
    expected=dict(data); expected["overrides"]={**old, **MODERN}
    if parsed!=expected: raise ValueError("unexpected TOML difference")
    return out

def legacy_profile(text):
    if re.search(r"^\s*\[",text,re.M): raise ValueError("legacy env.ini has sections; edit manually")
    eol="\r\n" if "\r\n" in text else "\n"
    lines=text.splitlines(keepends=True)
    found=set()
    for i,line in enumerate(lines):
        m=re.match(r"\s*([A-Z_]+)\s*=\s*(.*?)\s*$",line)
        if not m or m.group(1) not in LEGACY: continue
        k=m.group(1)
        if k in found: raise ValueError(f"duplicate legacy override: {k}")
        found.add(k)
        if m.group(2)!=LEGACY[k]: lines[i]=f"{k} = {LEGACY[k]}{eol}"
    out="".join(lines)
    if len(found)<len(LEGACY):
        if out and not out.endswith("\n"): out+=eol
        out+="".join(f"{k} = {v}{eol}" for k,v in LEGACY.items() if k not in found)
    return out

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument("runner",type=pathlib.Path,help="directory containing launcher and settings")
    ap.add_argument("--apply",action="store_true",help="explicitly edit runner input settings, with backup")
    a=ap.parse_args()
    if not a.runner.is_dir(): ap.error("runner directory not found")
    modern=a.runner/"lmb.toml"; legacy=a.runner/"env.ini"
    if modern.is_file():
        file,transform=modern,modern_profile
    elif (a.runner/"launcher.cmd").is_file() and (a.runner/"options.ini").is_file():
        file,transform=legacy,legacy_profile
    else: ap.error("no recognized LMB configuration; launch once then close the runner")
    raw=file.read_bytes() if file.exists() else b""
    bom=codecs.BOM_UTF8 if raw.startswith(codecs.BOM_UTF8) else b""
    old=raw[len(bom):].decode("utf-8")
    new=transform(old)
    print(f"Settings: {file}")
    print("Input profile already matches." if new==old else "Input profile needs changes.")
    print("This does NOT verify or install the TrueKeys DLL.")
    if new!=old and a.apply:
        backup=file.with_name(file.name+".before-trukey")
        if backup.exists(): raise ValueError(f"Backup already exists: {backup}; no changes made")
        if file.exists():
            with backup.open("xb") as f: f.write(raw)
        temp=file.with_name(file.name+".trukey-tmp")
        with temp.open("xb") as f: f.write(bom+new.encode("utf-8"))
        temp.replace(file)
        print(f"Updated input settings. Backup: {backup}" if backup.exists() else "Created env.ini.")
    elif new!=old:
        print("Dry run only. Close runner before using --apply.")

if __name__ == "__main__":
    try: main()
    except (OSError,ValueError) as e:
        print(f"Stopped: {e}",file=sys.stderr); sys.exit(1)
