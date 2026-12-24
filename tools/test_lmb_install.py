import pathlib
import tempfile
import unittest
from lmb_install import probe, DLL, MANIFEST

class InstallerTests(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory()
        self.root=pathlib.Path(self.tmp.name)
        self.src=self.root/"package.dll"
        self.src.write_bytes(b"MZtest")
        self.runner=self.root/"runner"
        self.runner.mkdir()
    def tearDown(self): self.tmp.cleanup()
    def modern(self):
        (self.runner/"larp-launcher.exe").touch()
        p=self.runner/"lmb.toml"; p.write_bytes(b"[overrides]\nLARP_CONTROLS = 'keyboard'\n")
        return p
    def test_modern_roundtrip_preserves_everything_else(self):
        p=self.modern(); before=p.read_bytes()
        mods=self.runner/"mods"; mods.mkdir(); other=mods/"other.dll"; other.write_bytes(b"original")
        probe(self.runner,self.src,"check")
        self.assertFalse((mods/DLL).exists())
        probe(self.runner,self.src,"install")
        self.assertTrue((mods/MANIFEST).exists())
        self.assertEqual((mods/DLL).read_bytes(),self.src.read_bytes())
        with self.assertRaises(ValueError): probe(self.runner,self.src,"install")
        probe(self.runner,self.src,"uninstall")
        self.assertFalse((mods/DLL).exists())
        self.assertEqual(p.read_bytes(),before)
        self.assertEqual(other.read_bytes(),b"original")
    def test_legacy(self):
        (self.runner/"launcher.cmd").touch()
        (self.runner/"options.ini").touch()
        p=self.runner/"env.ini"; p.write_bytes(b"LARP_CONTROLS=keyboard\n")
        probe(self.runner,self.src,"install")
        probe(self.runner,self.src,"uninstall")
        self.assertEqual(p.read_bytes(),b"LARP_CONTROLS=keyboard\n")
    def test_unknown_layout_does_not_create_mods(self):
        with self.assertRaises(ValueError): probe(self.runner,self.src,"install")
        self.assertFalse((self.runner/"mods").exists())
    def test_modified_probe_not_removed(self):
        self.modern(); probe(self.runner,self.src,"install")
        target=self.runner/"mods"/DLL; target.write_bytes(b"MZmodified")
        with self.assertRaises(ValueError): probe(self.runner,self.src,"uninstall")
        self.assertEqual(target.read_bytes(),b"MZmodified")
