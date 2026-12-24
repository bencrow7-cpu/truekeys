import pathlib,tempfile,unittest
import lmb_r39_shared as m
import lmb_r38_shared as r38
import lmb_r37_install as old

class Shared(unittest.TestCase):
    def setUp(self):
        t=tempfile.TemporaryDirectory(); self.addCleanup(t.cleanup)
        self.root=pathlib.Path(t.name)/"runner"; self.root.mkdir()
        self.game=pathlib.Path(t.name)/"game"; self.game.mkdir()
        self.src=pathlib.Path(t.name)/"package"; self.src.mkdir()
        self.cfg=self.root/"lmb.toml"; self.cfg.write_text('[controls]\nkbm_enabled = true\nkeyboard_driving = true\npreset = "vodka"\n[graphics]\nmode = "test"\n')
        (self.root/"larp-launcher.exe").touch()
        data={old.DLL:b"MZfake","truekeys.ini":b"# Trukey v1.5 Candidate R37: test\n","input_icons_truekeys.gfx":b"GFXfake"}
        for n,b in data.items(): (self.src/n).write_bytes(b)
        (self.src/"SHA256SUMS.txt").write_text("\n".join(f"{old.sha(b)}  {n}" for n,b in data.items()))
    def test_clean(self):
        before=self.cfg.read_bytes();m.run(self.root,self.game,"check");self.assertEqual(before,self.cfg.read_bytes())
        self.assertFalse((self.root/m.STATE).exists())
        m.run(self.root,self.game,"install");self.assertIn(b"kbm_enabled = false",self.cfg.read_bytes())
        self.assertIn(b"keyboard_driving = false",self.cfg.read_bytes())
        self.assertIn(b'preset = "vodka"',self.cfg.read_bytes())
        self.assertFalse((self.root/"mods").exists())
        m.run(self.root,self.game,"install")
        m.run(self.root,self.game,"restore");self.assertEqual(before,self.cfg.read_bytes())
    def test_migrate(self):
        old.run(self.root,self.src,"install");before=self.cfg.read_bytes()
        mods=self.root/"mods";(mods/"unrelated.dll").touch()
        m.run(self.root,self.game,"check");self.assertTrue((mods/old.DLL).exists())
        m.run(self.root,self.game,"install")
        self.assertFalse((mods/old.DLL).exists());self.assertTrue((mods/"unrelated.dll").exists())
        self.assertTrue((self.root/m.STATE/("r37-"+old.DLL)).exists())
        m.run(self.root,self.game,"restore");self.assertEqual(before,self.cfg.read_bytes())
    def test_changed_r37_settings_preserved(self):
        old.run(self.root,self.src,"install")
        self.cfg.write_text(self.cfg.read_text().replace('mode = "test"', 'mode = "custom"'))
        before=self.cfg.read_bytes()
        m.run(self.root,self.game,"check"); self.assertEqual(before,self.cfg.read_bytes())
        m.run(self.root,self.game,"install")
        self.assertIn(b'mode = "custom"',self.cfg.read_bytes())
        self.assertFalse((self.root/"mods"/old.DLL).exists())
        m.run(self.root,self.game,"restore");self.assertEqual(before,self.cfg.read_bytes())
    def test_changed_r37_payload_refused(self):
        old.run(self.root,self.src,"install")
        mods=self.root/"mods"; (mods/old.DLL).write_bytes(b"changed")
        before=self.cfg.read_bytes()
        with self.assertRaises(ValueError):m.run(self.root,self.game,"install")
        self.assertEqual(before,self.cfg.read_bytes())
        self.assertEqual((mods/old.DLL).read_bytes(),b"changed")
    def test_r38_changed_settings_preserved(self):
        r38.run(self.root,self.game,"install")
        prior=self.root/r38.STATE
        snapshot={p.name:p.read_bytes() for p in prior.iterdir()}
        self.cfg.write_text(self.cfg.read_text().replace('mode = "test"', 'mode = "custom"').replace("kbm_enabled = false","kbm_enabled = true"))
        before=self.cfg.read_bytes()
        m.run(self.root,self.game,"check");self.assertEqual(before,self.cfg.read_bytes())
        m.run(self.root,self.game,"install")
        self.assertIn(b'mode = "custom"',self.cfg.read_bytes())
        self.assertIn(b"kbm_enabled = false",self.cfg.read_bytes())
        self.assertEqual(snapshot,{p.name:p.read_bytes() for p in prior.iterdir()})
        m.run(self.root,self.game,"restore");self.assertEqual(before,self.cfg.read_bytes())
    def test_r39_reapply_preserves_new_settings(self):
        m.run(self.root,self.game,"install")
        prior=self.root/m.STATE
        snapshot={p.name:p.read_bytes() for p in prior.iterdir()}
        self.cfg.write_text(self.cfg.read_text().replace('mode = "test"', 'mode = "custom"').replace("kbm_enabled = false","kbm_enabled = true"))
        before=self.cfg.read_bytes()
        m.run(self.root,self.game,"install")
        self.assertTrue((self.root/(m.STATE+"-1")/m.RECORD).exists())
        self.assertEqual(snapshot,{p.name:p.read_bytes() for p in prior.iterdir()})
        m.run(self.root,self.game,"restore");self.assertEqual(before,self.cfg.read_bytes())
    def test_restore_refuses_changes(self):
        m.run(self.root,self.game,"install")
        self.cfg.write_text(self.cfg.read_text().replace('mode = "test"', 'mode = "custom"'))
        with self.assertRaises(ValueError):m.run(self.root,self.game,"restore")
        self.assertIn(b'mode = "custom"',self.cfg.read_bytes())
    def test_competing_refused(self):
        mods=self.root/"mods";mods.mkdir();(mods/"jf_pc_native_controls.dll").touch()
        with self.assertRaises(ValueError):m.run(self.root,self.game,"install")
    def test_game_mismatch(self):
        self.cfg.write_text('[meta]\ngame_dir = "wrong"\n')
        with self.assertRaises(ValueError):m.run(self.root,self.game,"check")
