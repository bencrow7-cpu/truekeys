import pathlib,tempfile,unittest
import lmb_r40_shared as m
import lmb_r39_shared as r39
import contextlib, io
from input_ownership_r40 import inventory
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

    def test_r39_migration(self):
        r39.run(self.root,self.game,"install")
        prior=self.root/r39.STATE
        snapshot={p.name:p.read_bytes() for p in prior.iterdir()}
        self.cfg.write_text(self.cfg.read_text().replace('mode = "test"', 'mode = "custom"'))
        before=self.cfg.read_bytes()
        m.run(self.root,self.game,"check");self.assertEqual(before,self.cfg.read_bytes())
        m.run(self.root,self.game,"install")
        self.assertEqual(snapshot,{p.name:p.read_bytes() for p in prior.iterdir()})
        self.assertEqual(before,self.cfg.read_bytes())
        self.assertTrue((self.root/m.STATE/m.RECORD).exists())
    def test_exact_jf_game_plugins(self):
        plugins=self.game/"plugins";plugins.mkdir()
        dll=plugins/"NaTiVe_InPuT.DLL"; dll.write_bytes(b"test")
        before=self.cfg.read_bytes()
        for action in ("check","install"):
            with self.assertRaisesRegex(ValueError,"NaTiVe_InPuT.DLL"): m.run(self.root,self.game,action)
            self.assertEqual(before,self.cfg.read_bytes())
            self.assertEqual(dll.read_bytes(),b"test")
            self.assertFalse((self.root/m.STATE).exists())
    def test_exact_jf_runner_root(self):
        (self.root/"native_input.dll").touch()
        with self.assertRaisesRegex(ValueError,"native_input.dll"): m.run(self.root,self.game,"check")
    def test_disabled_named_file_and_vise_core_not_blocked(self):
        plugins=self.game/"plugins";plugins.mkdir()
        (plugins/"native_input.dll.disabled").touch()
        (plugins/"vise-menu.asi").touch()
        (plugins/"vise-mnk.asi").touch()
        cfg=plugins/"vise-mnk.ini";cfg.write_text("[vise-mnk]\nenabled = 0\n")
        before=cfg.read_bytes()
        out=io.StringIO()
        with contextlib.redirect_stdout(out): m.run(self.root,self.game,"install")
        self.assertIn("enabled=off",out.getvalue())
        self.assertIn("core/mod framework",out.getvalue())
        self.assertEqual(before,cfg.read_bytes())
        self.assertTrue((plugins/"vise-menu.asi").exists())
    def test_vise_enabled_warning_readonly(self):
        plugins=self.root/"plugins";plugins.mkdir()
        (plugins/"vise-mnk.asi").touch()
        cfg=plugins/"vise-mnk.ini";cfg.write_text("enabled = 1\n")
        out=io.StringIO()
        with contextlib.redirect_stdout(out): m.run(self.root,self.game,"check")
        self.assertIn("enabled=on",out.getvalue())
        self.assertEqual(cfg.read_text(),"enabled = 1\n")
        self.assertFalse((self.root/m.STATE).exists())
    def test_vodka_executable_adjacent_candidate(self):
        vodka=self.src/"vodka";vodka.mkdir()
        exe=vodka/"runner.exe";exe.touch()
        cfg=vodka/"bindings.ini";cfg.write_text("Enabled = 1\n")
        (self.game/"bindings.ini").write_text("Enabled = 0\n")
        out=io.StringIO()
        with contextlib.redirect_stdout(out): inventory(self.game,vodka_exe=exe)
        self.assertIn("beside selected VODKA executable",out.getvalue())
        self.assertEqual(cfg.read_text(),"Enabled = 1\n")
        self.assertEqual((self.game/"bindings.ini").read_text(),"Enabled = 0\n")
        (vodka/"native_input.dll").touch()
        with self.assertRaisesRegex(ValueError,"native_input.dll"): inventory(self.game,vodka_exe=exe)
