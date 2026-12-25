"""Exact R51 mapping, backend wiring and lean distribution contract."""
from pathlib import Path
import sys
import tempfile
import unittest
ROOT=Path(__file__).resolve().parents[1]
EXPECTED={
    "truekeys.exe","truekeys.dll","lmb-helper.exe","truekeys.ini",
    "input_icons_truekeys.gfx","USER-GUIDE.md","LICENSE.txt","THIRD-PARTY.txt",
    "BUILD-PROVENANCE.txt","SHA256SUMS.txt",
}

def verify_package(folder):
    folder=Path(folder)
    actual={p.name for p in folder.iterdir()}
    if actual != EXPECTED:
        raise ValueError(f"Missing: {sorted(EXPECTED-actual)}; extra: {sorted(actual-EXPECTED)}")
    for name in EXPECTED:
        p=folder/name
        if not p.is_file() or p.stat().st_size==0:
            raise ValueError(f"Missing or empty required file: {name}")

class RC11(unittest.TestCase):
    def test_exact_mapping_body(self):
        old=(ROOT/"config/truekeys-swingers-rc10.ini").read_bytes()
        new=(ROOT/"config/truekeys-swingers-rc11.ini").read_bytes()
        header,body=new.split(b"\n",1)
        self.assertTrue(header.startswith(b"# Trukey v1.5 Candidate R52:"))
        self.assertEqual(old.split(b"\n",1)[1],body)
        self.assertNotIn(b"r49_armed_shove",body)

    def test_shared_backend_wiring(self):
        s=(ROOT/"installer/src/app/runner_adapters.rs").read_text(encoding="utf-8")
        self.assertIn("trait SharedBackend",s)
        self.assertIn("run_shared_with(&mut backend, operation)",s)
        flow=s[s.index("fn run_shared_with"):s.index("struct BundledSharedBackend")]
        self.assertLess(flow.index("backend.execute(SharedOperation::Check)"),flow.index("backend.install_runtime"))
        self.assertLess(flow.index("backend.install_runtime"),flow.index("backend.execute(SharedOperation::Install)"))

    def test_package_allowlist_rejects_extra_and_missing_files(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)
            for name in EXPECTED: (p/name).write_bytes(b"fixture")
            verify_package(p)
            extra=p/"BASELINE-99.md";extra.write_bytes(b"history")
            with self.assertRaises(ValueError): verify_package(p)
            extra.unlink()
            (p/"LICENSE.txt").unlink()
            with self.assertRaises(ValueError): verify_package(p)

if __name__=="__main__":
    if len(sys.argv)==3 and sys.argv[1]=="--package":
        verify_package(sys.argv[2])
        print("Lean package contains exactly ten required files")
    else:
        unittest.main()
