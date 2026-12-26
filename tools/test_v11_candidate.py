"""1.1 RC1 static preflight: preserve all accepted rows, only add gated native actions."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]
ROWS = {
    "r55_activity_x": ("N", "CONTEXT_X"),
    "r55_activity_navigation": ("Left", "SCRIPT_PAD_LEFT"),
    "r55_activity_right": ("Right", "SCRIPT_PAD_RIGHT"),
    "r55_activity_up": ("Up", "SCRIPT_PAD_UP"),
    "r55_activity_down": ("Down", "SCRIPT_PAD_DOWN"),
    "r55_activity_view": ("C", "SCRIPT_RS"),
    "r55_activity_option": ("R", "SCRIPT_RLEFT"),
}
def sections(text):
    result = {}
    current = ""
    for line in text.splitlines():
        raw = line.split("#", 1)[0].strip()
        if not raw:
            continue
        if raw.startswith("["):
            current = raw[1:-1].split(":", 1)[0].strip()
            result[current] = []
        else:
            result[current].append(raw)
    return result

class V11(unittest.TestCase):
    def test_inherited_rows_unchanged(self):
        old = sections((ROOT / "config/truekeys-swingers-rc13.ini").read_text())
        path = ROOT / "config/truekeys-swingers-1.1-rc1.ini"
        self.assertTrue(path.read_text().startswith("# TrueKeYs Swingers Edition 1.1 RC1:"))
        new = sections(path.read_text())
        for name, values in old.items():
            self.assertEqual(values, new[name], name)
        self.assertEqual(set(new) - set(old), {"r55_firearm_context"} | set(ROWS) | {s+"_cancelled" for s in ROWS})
        for section,(key,action) in ROWS.items():
            self.assertEqual(new[section], [f"{key} = {action}"])
            self.assertEqual(new[section+"_cancelled"], [f"{key} ="])
        self.assertEqual(new["r55_firearm_context"], [])
        self.assertFalse(any("pad:" in row for name in set(new)-set(old) for row in new[name]))
    def test_prompt_gates_and_editor(self):
        runtime = (ROOT / "crates/controls/src/lib.rs").read_text()
        interaction = (ROOT / "crates/controls/src/interaction.rs").read_text()
        editor = (ROOT / "installer/src/editor/binding_context.rs").read_text()
        self.assertIn("initial_aim || initial_strike", runtime)
        self.assertIn("!(r55 && confirmed_firearm)", interaction)
        self.assertIn("r55 && r32_activity && aim && hand_empty", runtime)
        self.assertIn("ACTIVITY_PROMPTS.into_iter().zip", runtime)
        for section,(_,action) in ROWS.items():
            self.assertIn(f'("{section}", "{section}_cancelled", "{action}")', interaction)
            for label in (section,section+"_cancelled"):
                self.assertIn(f'section: "{label}"', editor)
        self.assertIn("token.contains(',')", interaction)
        self.assertLess(runtime.index("let r55_activity_eligible"),runtime.index("let (with_held, held_layers)"))
    def test_version_and_focus(self):
        build=(ROOT/"installer/build.rs").read_text()
        ui=(ROOT/"installer/src/ui/mod.rs").read_text()
        workflow=(ROOT/".github/workflows/swingers-v1.1-rc1.yml").read_text()
        self.assertIn('Some("v1.1-rc1")',build)
        self.assertIn('TRUEKEYS_EDITION_VERSION=1.1 RC1',build)
        self.assertIn('option_env!("TRUEKEYS_EDITION_VERSION")',ui)
        self.assertIn('VODKA: active development',ui)
        self.assertIn('Legacy installation/restore',ui)
        for s in ['trukey-1.1-rc1','TRUKEY_CANDIDATE: v1.1-rc1','truekeys-swingers-1.1-rc1.ini','test_v11_candidate.py','TrueKeYs-Swingers-Edition-1.1-RC1-Windows-x64']:
            self.assertIn(s,workflow)

if __name__ == "__main__": unittest.main()
