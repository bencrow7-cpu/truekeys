"""Baseline 17 acceptance: exact gameplay rows, production diagnostics, confirmed fixes."""
import sys
import unittest
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
def sections(path):
    result = {}
    current = ""
    for line in path.read_text(encoding="utf-8").splitlines():
        raw = line.split("#", 1)[0].strip()
        if not raw: continue
        if raw.startswith("["):
            current = raw
            result[current] = []
        else:
            result[current].append(raw)
    return result

class Production(unittest.TestCase):
    def test_config(self):
        old = sections(ROOT / "config/truekeys-swingers-1.1-rc5.ini")
        new = sections(ROOT / "config/truekeys-swingers-1.1.ini")
        old.pop("[r56_diagnostic_capture : -]")
        old.pop("[r57_diagnostic_capture : -]")
        change = {"log = on":"log = off", "log_reads = on":"log_reads = off",
                  "diagnostic_dump_key = End":"diagnostic_dump_key =",
                  "diagnostic_record_key = Home":"diagnostic_record_key ="}
        for sec, rows in old.items():
            old[sec] = [change.get(x,x) for x in rows]
        self.assertEqual(old, new)
        self.assertIn("overlay_key = F4", new["[options]"])
        self.assertNotIn("[r59_activity_entry : -]", new)
    def test_source(self):
        code = (ROOT / "crates/controls/src/lib.rs").read_text()
        self.assertNotIn("r59_menu_owner", code)
        self.assertNotIn("RC6 ENTRY:", code)
        self.assertIn("super::key_entry_flags(e, count)", code)
        self.assertIn("let r58_owner = if r58 && watch_interactions", code)
        self.assertIn("crate::devtools::script_activity_owner(base)", code)
        self.assertIn("cfg.diagnostic_dump_key = None", code)
        self.assertIn("cfg.diagnostic_record_key = None", code)
        self.assertIn("cfg.log = false", code)
        self.assertIn("cfg.log_reads = false", code)
        flow = (ROOT / ".github/workflows/swingers-v1.1-release.yml").read_text()
        self.assertIn("--features standin,production --target-dir", flow)
        self.assertIn("test_v11_release.py --runtime", flow)
        self.assertIn("test_rc11_backend_package.py --package verify-release", flow)
def verify_runtime(path):
    data = Path(path).read_bytes()
    assert data[:2] == b"MZ"
    assert b"r58_script_activity" in data, "Accepted script activity mapping missing"
    for marker in (b"RC6 ENTRY:", b"r59_activity_entry", b"RC5 SCRIPT OWNER:",
                   b"RC4 continuous diagnostics", b"DIAG_INPUT", b"DIAGNOSTICS: record=",
                   b"RC3 automatic comparison armed", b"MOUSE cadence:", b"HAND right hand:"):
        assert marker not in data, f"Diagnostic marker unexpectedly present: {marker!r}"
    print("Production binary marker check passed")
if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--runtime":
        verify_runtime(sys.argv[2])
    else:
        unittest.main()
