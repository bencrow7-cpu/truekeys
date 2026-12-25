"""R50 changes only installer adapter/context logic; never carry the rejected R49 route forward."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]

class RC9(unittest.TestCase):
    def test_frozen_mapping_body(self):
        old = (ROOT/"config/truekeys-swingers-rc7.ini").read_bytes()
        new = (ROOT/"config/truekeys-swingers-rc9.ini").read_bytes()
        header, body = new.split(b"\n",1)
        self.assertTrue(header.startswith(b"# Trukey v1.5 Candidate R50:"))
        self.assertEqual(body, old.split(b"\n",1)[1])
        self.assertIn(b"overlay_key = F4", body.splitlines())
        self.assertNotIn(b"r49_armed_shove", body)

    def test_adapter_and_context_wiring(self):
        src = ROOT/"installer/src"
        install=(src/"ui/install.rs").read_text(encoding="utf-8")
        shared=(src/"ui/lmb.rs").read_text(encoding="utf-8")
        bindings=(src/"ui/bindings.rs").read_text(encoding="utf-8")
        self.assertIn("runner_adapters::vodka_preflight", install)
        self.assertIn("runner_adapters::run_shared", shared)
        self.assertIn("runner_adapters::shared_result", shared)
        self.assertIn("runner_adapters::disk_status", shared)
        self.assertIn("Conditional gameplay mappings", bindings)
        self.assertIn("binding_context::routes_for_key", bindings)
        self.assertIn("binding_context::action_note", bindings)

if __name__=="__main__": unittest.main()
