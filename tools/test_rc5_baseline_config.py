"""R46 preserves Baseline 8 and checks that selected diagnostic strings are absent."""
import sys
import unittest
from pathlib import Path

CONFIG = Path(__file__).resolve().parents[1] / "config"

class Baseline8Config(unittest.TestCase):
    def test_rc5_exact_mapping_body_and_version(self):
        rc5 = (CONFIG / "truekeys-swingers-rc5.ini").read_bytes()
        header, body = rc5.split(b"\n", 1)
        self.assertTrue(header.startswith(b"# Trukey v1.5 Candidate R46:"))
        for version in ("rc2", "rc3", "rc4"):
            old = (CONFIG / f"truekeys-swingers-{version}.ini").read_bytes()
            self.assertEqual(body, old.split(b"\n", 1)[1])
        self.assertIn(b"overlay_key = F4", body.splitlines())

def verify_release_markers(path):
    data = Path(path).read_bytes()
    assert data[:2] == b"MZ", "Expected Windows binary"
    for marker in (b"MOUSE cadence:", b"HAND right hand:", b"R5 HAND ROUTE:", b"R25 THROW:"):
        assert marker not in data, f"Unexpected production diagnostic marker: {marker!r}"

if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--runtime":
        verify_release_markers(sys.argv[2])
        print("Selected diagnostic strings absent from optimized runtime")
    else:
        unittest.main()
