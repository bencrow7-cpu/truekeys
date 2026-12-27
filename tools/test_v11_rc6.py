"""RC6 invariants: no mapping changes, native script gate and safe host profile."""
import sys
import unittest
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
class RC6(unittest.TestCase):
    def test_mapping_body(self):
        old = (ROOT / "config/truekeys-swingers-1.1-rc5.ini").read_text().split("\n", 1)[1]
        header, new = (ROOT / "config/truekeys-swingers-1.1-rc6.ini").read_text().split("\n", 1)
        self.assertTrue(header.startswith("# TrueKeYs Swingers Edition 1.1 RC6:"))
        self.assertTrue(new.startswith(old))
        self.assertEqual([x for x in new[len(old):].splitlines() if x and not x.startswith("#")], ["[r59_activity_entry : -]"])
    def test_runtime_wiring(self):
        code = (ROOT / "crates/controls/src/lib.rs").read_text()
        self.assertIn('let menu_here = k.menu_ok', code)
        self.assertIn('let r58_owner = if r58 && watch_interactions', code)
        self.assertIn('super::key_entry_flags(e, count)', code)
        self.assertNotIn('RC6 ENTRY:', code)
        self.assertNotIn('r59_menu_owner', code)
        vodka = (ROOT / "crates/controls/src/vodka.rs").read_text()
        self.assertIn('first_file(own_files(', vodka)
        self.assertIn('write_existing_checked', vodka)
        ui = (ROOT / "installer/src/ui/mod.rs").read_text()
        self.assertIn('self.bindings.saved_for_close(&self.shared)', ui)
def verify_runtime(path):
    data = Path(path).read_bytes()
    assert data[:2] == b"MZ"
    for marker in (b"RC6 ENTRY:", b"r59_activity_entry", b"RC5 SCRIPT OWNER", b"RC4 continuous diagnostics", b"DIAG_INPUT"):
        assert marker in data, marker
if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--runtime":
        verify_runtime(sys.argv[2])
    else:
        unittest.main()
