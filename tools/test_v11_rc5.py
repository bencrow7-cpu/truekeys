"""RC5 candidate-specific mapping and diagnostic regression gates."""
import sys
import unittest
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]

class RC5(unittest.TestCase):
    def test_mapping_delta(self):
        old = (ROOT / "config/truekeys-swingers-1.1-rc4.ini").read_text().split("\n", 1)[1]
        header, new = (ROOT / "config/truekeys-swingers-1.1-rc5.ini").read_text().split("\n", 1)
        self.assertTrue(header.startswith("# TrueKeYs Swingers Edition 1.1 RC5:"))
        self.assertTrue(new.startswith(old))
        delta = [line for line in new[len(old):].splitlines() if line and not line.startswith("#")]
        self.assertEqual(delta, ["[r58_script_activity : -]", "Mouse1 = key:Mouse1", "Mouse2 = key:Mouse2",
            "Left = key:Left", "Right = key:Right", "Up = key:Up", "Down = key:Down"])
        self.assertIn("log = on", new)
        self.assertIn("log_reads = on", new)
        self.assertIn("[r57_diagnostic_capture : -]", new)
    def test_runtime_wiring(self):
        code = (ROOT / "crates/controls/src/lib.rs").read_text()
        mapper = (ROOT / "crates/controls/src/devtools.rs").read_text()
        self.assertIn('if r56 && !r58 && aim', code)
        self.assertIn('rc4_activity_reads(r57 && !r58', code)
        self.assertIn('crate::devtools::script_activity_owner(base)', code)
        self.assertIn('r58_activity_gate.step(r58_owner', code)
        self.assertIn('let r31_owned = r58_activity ||', code)
        self.assertIn('chain = k.cfg.with_layer(chain, "r58_script_activity")', code)
        self.assertIn('k.dev.continuous(base, pad_mode', code)
        self.assertIn('r32(c + 0x128) != hash', mapper)
        self.assertIn('row[0x41] != 1', mapper)

def verify_runtime(path):
    data = Path(path).read_bytes()
    assert data[:2] == b"MZ"
    for marker in (b"RC5 SCRIPT OWNER", b"r58_script_activity", b"RC4 continuous diagnostics", b"DIAG_INPUT"):
        assert marker in data, marker
    print("Optimized RC5 diagnostic markers verified")

if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--runtime":
        verify_runtime(sys.argv[2])
    else:
        unittest.main()
