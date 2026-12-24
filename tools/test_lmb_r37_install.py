import hashlib, pathlib, tempfile, unittest
import lmb_r37_install as m

class InstallerTest(unittest.TestCase):
    def setUp(self):
        self.tmp=tempfile.TemporaryDirectory(); self.addCleanup(self.tmp.cleanup)
        self.root=pathlib.Path(self.tmp.name)/"runner"; self.root.mkdir()
        self.src=pathlib.Path(self.tmp.name)/"package"; self.src.mkdir()
        self.cfg=self.root/"lmb.toml"; self.cfg.write_bytes(b'[graphics]\nmode = "test"\n')
        (self.root/"larp-launcher.exe").touch()
        data={m.DLL:b"MZfake test", "truekeys.ini":b"# Trukey v1.5 Candidate R37: test\n", "input_icons_truekeys.gfx":b"GFXfake test"}
        for n,d in data.items(): (self.src/n).write_bytes(d)
        (self.src/"SHA256SUMS.txt").write_text("\n".join(f"{m.sha(d)}  {n}" for n,d in data.items()))
    def test_check(self):
        before=self.cfg.read_bytes();m.run(self.root,self.src,"check")
        self.assertEqual(before,self.cfg.read_bytes());self.assertFalse((self.root/"mods").exists())
    def test_install_uninstall(self):
        before=self.cfg.read_bytes();m.run(self.root,self.src,"install")
        self.assertIn(b'LARP_CONTROLS = "pad"',self.cfg.read_bytes())
        mods=self.root/"mods";(mods/"unrelated.dll").touch();(mods/"trukey_lmb_r37.log").touch()
        m.run(self.root,self.src,"uninstall");self.assertEqual(before,self.cfg.read_bytes())
        self.assertEqual({p.name for p in mods.iterdir()},{"unrelated.dll","trukey_lmb_r37.log"})
    def test_existing_probe(self):
        mods=self.root/"mods";mods.mkdir();(mods/"trukey_lmb_probe.dll").touch()
        before=self.cfg.read_bytes()
        with self.assertRaises(ValueError):m.run(self.root,self.src,"install")
        self.assertEqual(before,self.cfg.read_bytes())
    def test_modified_cfg_refuses(self):
        m.run(self.root,self.src,"install");self.cfg.write_text("changed = 1")
        with self.assertRaises(ValueError):m.run(self.root,self.src,"uninstall")
        self.assertTrue((self.root/"mods"/m.DLL).exists())
    def test_legacy_absent_env(self):
        self.cfg.unlink();(self.root/"larp-launcher.exe").unlink()
        (self.root/"launcher.cmd").touch();(self.root/"options.ini").touch()
        m.run(self.root,self.src,"install")
        self.assertTrue((self.root/"env.ini").is_file())
        self.assertTrue((self.root/"mods"/m.LEGACY).is_file())
        m.run(self.root,self.src,"uninstall");self.assertFalse((self.root/"env.ini").exists())
    def test_corrupt_package(self):
        (self.src/m.DLL).write_bytes(b"MZbad");before=self.cfg.read_bytes()
        with self.assertRaises(ValueError):m.run(self.root,self.src,"install")
        self.assertEqual(before,self.cfg.read_bytes());self.assertFalse((self.root/"mods").exists())
    def test_modified_dll_refuses(self):
        m.run(self.root,self.src,"install");(self.root/"mods"/m.DLL).write_bytes(b"MZchanged")
        with self.assertRaises(ValueError):m.run(self.root,self.src,"uninstall")
        self.assertTrue((self.root/"mods"/m.RECEIPT).exists())
