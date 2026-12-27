"""RC3 retains existing mappings and adds narrowly gated candidate layers."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

class RC3(unittest.TestCase):
    def test_unchanged_rc2_rows_and_exact_new_sections(self):
        old = (ROOT / "config/truekeys-swingers-1.1-rc2.ini").read_text().split("\n", 1)[1]
        header, new = (ROOT / "config/truekeys-swingers-1.1-rc3.ini").read_text().split("\n", 1)
        self.assertTrue(header.startswith("# TrueKeYs Swingers Edition 1.1 RC3:"))
        self.assertTrue(new.startswith(old))
        self.assertIn("log_reads = on", new)
        self.assertIn("write_watch = off", new)
        sections = {}
        for line in new[len(old):].splitlines():
            line = line.split("#", 1)[0].strip()
            if line.startswith("["):
                section = line[1:-1].split(":", 1)[0].strip()
                sections[section] = []
            elif line:
                sections[section].append(line)
        self.assertEqual(sections, {
            "r56_firearm_strike_aim": ["Mouse2 = key:NumDecimal CONTEXT_LT"],
            "r56_activity_context_rt": ["Mouse1 = CONTEXT_RT"],
            "r56_activity_context_rt_cancelled": ["Mouse1 ="],
            "r56_activity_script_rt": ["Mouse1 = SCRIPT_RT"],
            "r56_activity_script_rt_cancelled": ["Mouse1 ="],
            "r56_activity_dance": ["Mouse1 = DANCE"],
            "r56_activity_dance_cancelled": ["Mouse1 ="],
            "r56_diagnostic_capture": [],
        })

    def test_runtime_routes_and_diagnostic_gate(self):
        code = (ROOT / "crates/controls/src/lib.rs").read_text()
        dev = (ROOT / "crates/controls/src/devtools.rs").read_text()
        hints = (ROOT / "crates/controls/src/interaction.rs").read_text()
        flow = (ROOT / ".github/workflows/swingers-v1.1-rc3.yml").read_text()
        self.assertIn('if r12 && confirmed_firearm && watch_interactions && combat_context', code)
        self.assertIn('k.cfg.binds_in("firearm_strike", key)', code)
        self.assertIn('r56_script_safe && r31_eligible && !r32_activity && !aim', code)
        self.assertIn('runtime::INTERACTIONS.exact_rt_hint', code)
        self.assertIn('matching.next().is_none()', hints)
        self.assertIn('eligible && empty && !aim && exact_direction', hints)
        self.assertIn('c < 0x100 && host::os::async_key_down', code)
        self.assertIn('k.dev.auto_compare(base, pad_mode, &header)', code)
        self.assertIn('>= 120_000', dev)
        self.assertIn('self.auto_count < 12', dev)
        self.assertIn('r.automatic', dev)
        self.assertIn('truekeys-diagnostic-status.txt', dev)
        self.assertIn('trukey-1.1-rc3', flow)
        self.assertIn('--features standin --target-dir', flow)
        self.assertNotIn('--features standin,production', flow)
        self.assertIn('--features truekeys-runtime/production', flow)

def verify_runtime(path):
    data = Path(path).read_bytes()
    assert data[:2] == b"MZ"
    for marker in (b"DIAG_INPUT", b"RC3 automatic comparison armed", b"DIAGNOSTICS: record=", b"MOUSE cadence:", b"HAND right hand:"):
        assert marker in data, f"Missing diagnostic marker: {marker!r}"
    print("RC3 optimized runtime contains ordinary and automatic comparison diagnostics")

if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--runtime":
        verify_runtime(sys.argv[2])
    else:
        unittest.main()
