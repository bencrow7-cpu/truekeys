import unittest
import tomllib
from lmb_preflight import modern_profile, legacy_profile, MODERN, LEGACY

class ProfileTests(unittest.TestCase):
    def test_new_table_and_preserve_other_settings(self):
        s='[graphics]\nquality = "high"\n'
        out=modern_profile(s)
        self.assertTrue(out.startswith(s))
        self.assertEqual(tomllib.loads(out), {"graphics":{"quality":"high"},"overrides":MODERN})
        self.assertEqual(modern_profile(out),out)
    def test_existing_table_other_keys_preserved(self):
        s='[overrides]\r\nLARP_CONTROLS = "keyboard"\r\nUNRELATED = "keep"\r\n[other]\r\nx = 1\r\n'
        out=modern_profile(s)
        self.assertEqual(tomllib.loads(out),{"overrides":dict(MODERN,UNRELATED="keep"),"other":{"x":1}})
        self.assertNotIn("\n",out.replace("\r\n",""))
    def test_refuse_inline_overrides(self):
        with self.assertRaises(ValueError): modern_profile('overrides = {LARP_CONTROLS = "keyboard"}')
    def test_legacy_idempotence(self):
        out=legacy_profile("LARP_CONTROLS = keyboard\r\nOTHER = 1\r\n")
        self.assertIn("OTHER = 1\r\n",out)
        for key,value in LEGACY.items(): self.assertIn(f"{key} = {value}",out)
        self.assertEqual(legacy_profile(out),out)
    def test_duplicate_legacy(self):
        with self.assertRaises(ValueError): legacy_profile("LARP_CONTROLS=pad\nLARP_CONTROLS=keyboard\n")
