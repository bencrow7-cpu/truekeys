"""RC12 release-readiness wiring and exact approved mapping preservation."""
from pathlib import Path
import unittest
ROOT = Path(__file__).resolve().parents[1]

class RC12(unittest.TestCase):
    def test_unchanged_mapping_body(self):
        old = (ROOT / "config/truekeys-swingers-rc11.ini").read_bytes()
        new = (ROOT / "config/truekeys-swingers-rc12.ini").read_bytes()
        header, body = new.split(b"\n", 1)
        self.assertTrue(header.startswith(b"# Trukey v1.5 Candidate R53:"))
        self.assertEqual(body, old.split(b"\n", 1)[1])
        self.assertIn(b"overlay_key = F4", body.splitlines())
        self.assertNotIn(b"r49_armed_shove", body)
    def test_vodka_ui_uses_typed_operation_and_checked_target(self):
        src = (ROOT / "installer/src/ui/install.rs").read_text()
        self.assertIn("runner_adapters::run_vodka_with", src)
        self.assertIn("runner_adapters::vodka_register", src)
        self.assertIn("RunnerTarget::matches_vodka", src)
        self.assertIn("pending_ok && current_target && operation_ready", src)
        self.assertIn("!busy && can_install && can_act_on_target", src)
        self.assertIn("!busy && installed && can_act_on_target", src)
        self.assertIn('format!("Stopped: {error}")', src)
        self.assertIn("shared.register_runner_target(&done.target)", src)
    def test_shared_adapter_constructs_fresh_command(self):
        src = (ROOT / "installer/src/app/runner_adapters.rs").read_text()
        flow = src[src.index("impl SharedBackend for BundledSharedBackend"):src.index("pub fn run_shared")]
        self.assertIn("let mut cmd = helper_command", flow)
        self.assertIn("cmd.args", (ROOT / "installer/src/app/runner_adapters.rs").read_text())
        self.assertNotIn("self.cmd", flow)
    def test_guide_and_identity(self):
        guide = (ROOT / "docs/WINDOWS-USER-GUIDE.md").read_text()
        self.assertIn("Baseline 17", guide)
        self.assertIn("VODKA as the active target", guide)
        self.assertIn("LMB (Larp More Better) runner compatibility is currently broken", guide)
        workflow = (ROOT / ".github/workflows/swingers-rc12.yml").read_text()
        self.assertIn("TRUKEY_CANDIDATE: r54", workflow)
        self.assertIn("truekeys-swingers-rc13.ini", workflow)
        self.assertIn("r52_backend_", workflow)
        self.assertIn("r53_", workflow)
        self.assertIn("test_rc11_backend_package.py --package", workflow)

if __name__ == "__main__":
    unittest.main()
