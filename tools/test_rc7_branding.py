"""RC7 asset, installer labels, baseline mappings and cleanup policy."""
import unittest
from pathlib import Path
ROOT = Path(__file__).resolve().parents[1]
class RC7(unittest.TestCase):
    def test_config(self):
        prev=(ROOT/"config/truekeys-swingers-rc6.ini").read_bytes()
        new=(ROOT/"config/truekeys-swingers-rc7.ini").read_bytes()
        h,b=new.split(b"\n",1)
        self.assertTrue(h.startswith(b"# Trukey v1.5 Candidate R48:"))
        self.assertEqual(b,prev.split(b"\n",1)[1])
        self.assertIn(b"overlay_key = F4",b.splitlines())
    def test_asset(self):
        p=(ROOT/"installer/res/logo/swinger-edition.png").read_bytes()
        self.assertEqual(p[:8],b"\x89PNG\r\n\x1a\n")
        self.assertEqual(int.from_bytes(p[16:20],"big"),900)
        self.assertEqual(int.from_bytes(p[20:24],"big"),300)
        self.assertEqual(p[25],6)
        self.assertIn('include_bytes!("../../res/logo/swinger-edition.png")',(ROOT/"installer/src/ui/logo.rs").read_text(encoding="utf-8"))
    def test_ui(self):
        lmb=(ROOT/"installer/src/ui/lmb.rs").read_text(encoding="utf-8")
        self.assertIn("Remove obsolete installation backups",lmb)
        self.assertIn('self.run("--cleanup-backups", &ctx)',lmb)
        self.assertNotIn("Existing R38/R39 backups stay intact",lmb)
if __name__=="__main__": unittest.main()
