"""RC6 preserves the accepted mapping and internal identifiers."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NAME = "TrueKeYs Swingers Edition"

class ReleaseBranding(unittest.TestCase):
    def test_exact_baseline_9_mapping(self):
        old = (ROOT / "config/truekeys-swingers-rc5.ini").read_bytes()
        new = (ROOT / "config/truekeys-swingers-rc6.ini").read_bytes()
        header, body = new.split(b"\n", 1)
        self.assertTrue(header.startswith(b"# Trukey v1.5 Candidate R47:"))
        self.assertEqual(body, old.split(b"\n", 1)[1])
        self.assertIn(b"overlay_key = F4", body.splitlines())

    def test_visible_name_and_compatibility_identity(self):
        main = (ROOT / "installer/src/main.rs").read_text(encoding="utf-8")
        bar = (ROOT / "installer/src/ui/mod.rs").read_text(encoding="utf-8")
        resource = (ROOT / "installer/res/truekeys.rc").read_text(encoding="utf-8")
        manifest = (ROOT / "installer/res/truekeys.manifest").read_text(encoding="utf-8")
        self.assertIn(f'PRODUCT_NAME: &str = "{NAME}"', main)
        self.assertIn(".with_title(PRODUCT_NAME)", main)
        self.assertIn('.with_app_id("truekeys")', main)
        self.assertIn("RichText::new(crate::PRODUCT_NAME)", bar)
        self.assertIn(f'"{NAME}"', resource)
        self.assertIn('"truekeys.exe"', resource)
        self.assertIn(f"{NAME} installer and bindings editor", manifest)
        self.assertTrue((ROOT / "docs/SWINGERS-RC6.md").read_text(encoding="utf-8").startswith(f"# {NAME}"))

def verify_installer(path):
    data = Path(path).read_bytes()
    assert data[:2] == b"MZ", "Expected Windows executable"
    assert NAME.encode("utf-16le") in data, "Missing Windows product name"
    assert "truekeys.exe".encode("utf-16le") in data, "Missing compatible executable identity"
    print("Windows product name and original filename present")

if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--installer":
        verify_installer(sys.argv[2])
    else:
        unittest.main()
