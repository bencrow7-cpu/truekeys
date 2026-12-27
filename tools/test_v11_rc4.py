"""RC4 preserves RC3 configuration and adds automatic diagnostic/candidate scopes."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
class RC4(unittest.TestCase):
    def test_mapping_delta(self):
        old = (ROOT / "config/truekeys-swingers-1.1-rc3.ini").read_text().split("\n", 1)[1]
        header,new = (ROOT / "config/truekeys-swingers-1.1-rc4.ini").read_text().split("\n", 1)
        self.assertTrue(header.startswith("# TrueKeYs Swingers Edition 1.1 RC4:"))
        self.assertTrue(new.startswith(old))
        delta = [line for line in new[len(old):].splitlines() if line and not line.startswith("#")]
        self.assertEqual(delta, ["[r57_firearm_strike_aim : -]", "Mouse2 = key:NumDecimal key:Mouse2", "V = key:F23", "[r57_activity_direction : -]", "Left = key:Left", "[r57_diagnostic_capture : -]"])
        self.assertIn("log = on", new)
        self.assertIn("log_reads = on", new)

    def test_automatic_capture_and_no_overwrite(self):
        dev = (ROOT / "crates/controls/src/devtools.rs").read_text()
        code = (ROOT / "crates/controls/src/lib.rs").read_text()
        host = (ROOT / "crates/host/src/sys.rs").read_text()
        self.assertIn('if (first && self.continuous_at == 0) || changed || expired', dev)
        self.assertIn('self.dump(base, header, hashes, name_of, extra, first)', dev)
        self.assertIn('File::create_new(&path)', dev)
        self.assertIn('Self::open_write(path, CREATE_NEW)', host)
        self.assertIn('k.dev.continuous(base, pad_mode', code)
        self.assertIn('cfg.log_reads = true', code)
        self.assertIn('cfg!(feature = "production")', code)

def verify_runtime(path):
    data = Path(path).read_bytes()
    assert data[:2] == b"MZ"
    for marker in (b"RC4 continuous diagnostics", b"RC4 ACTIVITY EVIDENCE", b"DIAG_INPUT", b"DIAGNOSTICS: record="):
        assert marker in data, marker
    print("Optimized RC4 diagnostic markers verified")

if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--runtime":
        verify_runtime(sys.argv[2])
    else:
        unittest.main()
