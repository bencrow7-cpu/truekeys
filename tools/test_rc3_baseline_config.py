"""R44 must not change the user-approved Baseline 7 control mappings."""
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

class Baseline7Config(unittest.TestCase):
    def test_candidate_header_and_exact_mapping_body(self):
        rc2 = (ROOT / "config/truekeys-swingers-rc2.ini").read_bytes()
        rc3 = (ROOT / "config/truekeys-swingers-rc3.ini").read_bytes()
        header, body = rc3.split(b"\n", 1)
        self.assertTrue(header.startswith(b"# Trukey v1.5 Candidate R44:"))
        self.assertEqual(rc2.split(b"\n", 1)[1], body)
        self.assertIn(b"overlay_key = F4", body.splitlines())

if __name__ == "__main__":
    unittest.main()
