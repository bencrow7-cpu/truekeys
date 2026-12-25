"""RC4 preserves the approved RC2 and tested RC3 mapping bodies verbatim."""
import unittest
from pathlib import Path

CONFIG = Path(__file__).resolve().parents[1] / "config"

class Baseline7Config(unittest.TestCase):
    def test_rc4_exact_mapping_body_and_version(self):
        rc4 = (CONFIG / "truekeys-swingers-rc4.ini").read_bytes()
        header, body = rc4.split(b"\n", 1)
        self.assertTrue(header.startswith(b"# Trukey v1.5 Candidate R45:"))
        for version in ("rc2", "rc3"):
            old = (CONFIG / f"truekeys-swingers-{version}.ini").read_bytes()
            self.assertEqual(body, old.split(b"\n", 1)[1])
        self.assertIn(b"overlay_key = F4", body.splitlines())

if __name__ == "__main__":
    unittest.main()
