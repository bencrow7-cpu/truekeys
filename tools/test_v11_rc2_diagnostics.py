"""RC2 is a diagnostic candidate, not a control-map change."""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

class DiagnosticCandidate(unittest.TestCase):
    def test_config_exact_except_diagnostics(self):
        old = (ROOT / "config/truekeys-swingers-1.1-rc1.ini").read_bytes().replace(b"\r\n", b"\n").split(b"\n", 1)[1]
        header, new = (ROOT / "config/truekeys-swingers-1.1-rc2.ini").read_bytes().replace(b"\r\n", b"\n").split(b"\n", 1)
        self.assertTrue(header.startswith(b"# TrueKeYs Swingers Edition 1.1 RC2:"))
        self.assertEqual(new, old.replace(b"log = on\n", b"log = on\nlog_reads = on\n", 1))
        for line in (b"log = on", b"log_reads = on", b"write_watch = off", b"diagnostic_record_key = Home", b"diagnostic_dump_key = End", b"overlay_key = F4"):
            self.assertIn(line, new.splitlines())

    def test_diagnostic_package_and_capture(self):
        workflow = (ROOT / ".github/workflows/swingers-v1.1-rc2.yml").read_text()
        runtime = (ROOT / "crates/controls/src/devtools.rs").read_text()
        hooks = (ROOT / "crates/controls/src/hooks.rs").read_text()
        build = (ROOT / "installer/build.rs").read_text()
        self.assertIn("trukey-1.1-rc2", workflow)
        self.assertIn("--release -p truekeys-runtime --features standin --target-dir", workflow)
        self.assertNotIn("--features standin,production", workflow)
        self.assertIn("--features truekeys-runtime/production", workflow)
        self.assertIn('Some("v1.1-rc2")', build)
        for evidence in ("DIAG_INPUT", "learn::HITS", "learn::SOURCES", "diagnostic_pad_capture(true)", "diagnostic_pad_capture(false)", "f.hashes", "f.pad_mode"):
            self.assertIn(evidence, runtime)
        for evidence in ("DIAG_PAD[0].fetch_or", "DIAG_PAD[0].fetch_and", "diagnostic_axis(1, raw)", "diagnostic_axis(2, raw)", "diagnostic_axis(6, y)"):
            self.assertIn(evidence, hooks)

def verify_runtime(path):
    binary = Path(path).read_bytes()
    assert binary[:2] == b"MZ", "Expected Windows binary"
    for marker in (b"MOUSE cadence:", b"HAND right hand:", b"R25 THROW:", b"DIAG_INPUT"):
        assert marker in binary, f"Missing diagnostic marker: {marker!r}"
    print("Optimized diagnostic runtime contains ordinary and RC2 recorder markers")

if __name__ == "__main__":
    if len(sys.argv) == 3 and sys.argv[1] == "--runtime":
        verify_runtime(sys.argv[2])
    else:
        unittest.main()
