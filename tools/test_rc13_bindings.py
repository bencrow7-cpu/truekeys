"""RC13 preflight: exact baseline, cheat-sheet coverage, and preview safety wiring."""
from pathlib import Path
import unittest
ROOT=Path(__file__).resolve().parents[1]
class RC13(unittest.TestCase):
    def test_body_frozen(self):
        old=(ROOT/'config/truekeys-swingers-rc12.ini').read_bytes()
        new=(ROOT/'config/truekeys-swingers-rc13.ini').read_bytes()
        self.assertTrue(new.startswith(b'# Trukey v1.5 Candidate R54:'))
        self.assertEqual(old.split(b'\n',1)[1],new.split(b'\n',1)[1])
    def test_cheat_sheet_coverage(self):
        ini=(ROOT/'config/truekeys-swingers-rc12.ini').read_text(encoding="utf-8")
        guide=(ROOT/'docs/BINDINGS-CHEAT-SHEET.md').read_text(encoding="utf-8")
        rows=[l for l in ini.splitlines() if l.strip() and not l.lstrip().startswith(('#','[')) and '=' in l]
        self.assertEqual(len(rows),470)
        self.assertIn('401 binding rows and 69 configuration rows',guide)
        for l in rows:
            k,v=map(str.strip,l.split('#',1)[0].split('=',1))
            self.assertIn(f'`{k}`',guide)
            if v: self.assertIn(f'`{v.replace("|",chr(92)+"|")}`',guide)
    def test_preview_and_protection(self):
        ui=(ROOT/'installer/src/ui/bindings.rs').read_text(encoding="utf-8")
        plan=(ROOT/'installer/src/editor/bundle_move.rs').read_text(encoding="utf-8")
        for term in ('bundle_move::plan','Apply as one undo step','No changes applied yet','ed.set_text(plan.document.text())'):
            self.assertIn(term,ui)
        for term in ('binding_context::scope','reserved(&from)','already has a mapping or alias','doc.clone()'):
            self.assertIn(term,plan)
if __name__=='__main__': unittest.main()
