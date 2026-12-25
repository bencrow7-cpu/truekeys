"""Tests for explicit RC7 cleanup: only verified obsolete snapshots are removed."""
import contextlib, io, json, pathlib, tempfile, unittest
import lmb_r40_shared as m

class Cleanup(unittest.TestCase):
    def setUp(self):
        tmp=tempfile.TemporaryDirectory(); self.addCleanup(tmp.cleanup)
        self.root=pathlib.Path(tmp.name).resolve()/"runner"; self.root.mkdir()
        self.game=self.root.parent/"game"; self.game.mkdir()
        (self.root/"larp-launcher.exe").touch()
        self.cfg=self.root/"lmb.toml"
        self.cfg.write_text('[controls]\nkbm_enabled = true\nkeyboard_driving = true\n')
        self.original=self.cfg.read_bytes()
        m.run(self.root,self.game,"install")
        self.current=self.cfg.read_bytes()

    def prior(self, name, schema, original=None):
        path=self.root/name; path.mkdir()
        original=self.original if original is None else original
        (path/"settings.original").write_bytes(original)
        (path/m.RECORD).write_text(json.dumps(dict(schema=schema, settings=self.cfg.name,
            before=m.sha(original), after=m.sha(self.current), existed=True)))
        return path

    def test_cleanup_then_restore(self):
        old=self.prior(m.PREVIOUS_STATES[0][1],38)
        old2=self.prior(m.PREVIOUS_STATES[1][1]+"-2",39)
        unrelated=self.root/"trukey-r39-runner-backup-other"; unrelated.mkdir()
        (unrelated/"notes.txt").write_text("keep")
        active=self.root/m.STATE
        before={p.name:p.read_bytes() for p in active.iterdir()}
        m.cleanup_backups(self.root,self.game)
        self.assertFalse(old.exists()); self.assertFalse(old2.exists())
        self.assertTrue((unrelated/"notes.txt").exists())
        self.assertEqual(before,{p.name:p.read_bytes() for p in active.iterdir()})
        self.assertEqual(self.current,self.cfg.read_bytes())
        m.run(self.root,self.game,"restore")
        self.assertEqual(self.original,self.cfg.read_bytes())

    def test_latest_numbered_receipt_protected(self):
        self.cfg.write_text('[controls]\nkbm_enabled = true\nkeyboard_driving = true\n[graphics]\nmode = "custom"\n')
        before=self.cfg.read_bytes()
        m.run(self.root,self.game,"install")
        latest=self.root/(m.STATE+"-1")
        self.assertTrue(latest.is_dir())
        m.cleanup_backups(self.root,self.game)
        self.assertFalse((self.root/m.STATE).exists())
        self.assertTrue((latest/m.RECORD).exists())
        m.run(self.root,self.game,"restore")
        self.assertEqual(before,self.cfg.read_bytes())

    def test_preserve_unknown_native_archive_and_invalid_receipt(self):
        archive=self.prior(m.PREVIOUS_STATES[0][1],38)
        (archive/"r37-truekeys.ini").write_text("original")
        damaged=self.prior(m.PREVIOUS_STATES[1][1],39)
        (damaged/"settings.original").write_text("damaged")
        m.cleanup_backups(self.root,self.game)
        self.assertTrue((archive/"r37-truekeys.ini").exists())
        self.assertEqual("damaged",(damaged/"settings.original").read_text())

    def test_changed_active_settings_blocks_all_cleanup(self):
        old=self.prior(m.PREVIOUS_STATES[0][1],38)
        self.cfg.write_bytes(self.current+b"\n# user change\n")
        with self.assertRaisesRegex(ValueError,"Active settings changed"):
            m.cleanup_backups(self.root,self.game)
        self.assertTrue(old.is_dir())

    def test_missing_active_receipt_blocks_cleanup(self):
        old=self.prior(m.PREVIOUS_STATES[0][1],38)
        (self.root/m.STATE/m.RECORD).unlink()
        with self.assertRaises(OSError): m.cleanup_backups(self.root,self.game)
        self.assertTrue(old.is_dir())

    def test_check_and_install_do_not_remove_backups(self):
        old=self.prior(m.PREVIOUS_STATES[0][1],38)
        m.run(self.root,self.game,"check")
        m.run(self.root,self.game,"install")
        self.assertTrue(old.is_dir())

if __name__=="__main__": unittest.main()
