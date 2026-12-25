"""R51 keeps the accepted R50 mapping body and worker verification contract."""
from pathlib import Path
import unittest
ROOT=Path(__file__).resolve().parents[1]

class RC10(unittest.TestCase):
    def test_exact_mapping_body(self):
        old=(ROOT/"config/truekeys-swingers-rc9.ini").read_bytes()
        new=(ROOT/"config/truekeys-swingers-rc10.ini").read_bytes()
        header,body=new.split(b"\n",1)
        self.assertTrue(header.startswith(b"# Trukey v1.5 Candidate R51:"))
        self.assertEqual(old.split(b"\n",1)[1],body)
        self.assertNotIn(b"r49_armed_shove",body)

    def test_verified_target_handoff(self):
        src=ROOT/"installer/src"
        install=(src/"ui/install.rs").read_text(encoding="utf-8")
        shared=(src/"ui/lmb.rs").read_text(encoding="utf-8")
        ui=(src/"ui/mod.rs").read_text(encoding="utf-8")
        target=(src/"app/runner_targets.rs").read_text(encoding="utf-8")
        self.assertIn("RunnerTarget::vodka",install)
        self.assertIn("shared.register_runner_target(&done.target)",install)
        self.assertIn("RunnerTarget::shared",shared)
        self.assertIn("shared.register_runner_target(&target)",shared)
        self.assertIn("pending_target_compatible",install)
        self.assertIn("pending_target_compatible",shared)
        self.assertIn("target.apply_registration(&mut self.settings)",ui)
        self.assertLess(target.index("settings.register_game_folder(&self.game)?"),target.index("settings.lmb_folder ="))
        self.assertNotIn("shared.settings.vodka_exe =",install)
        self.assertNotIn("shared.settings.vodka_exe =",shared)

if __name__=="__main__": unittest.main()
