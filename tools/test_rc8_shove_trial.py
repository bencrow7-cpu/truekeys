"""R49 is an isolated opt-in trial; all frozen R48 mappings remain byte-identical."""
from pathlib import Path
import unittest

ROOT = Path(__file__).resolve().parents[1]
class RC8(unittest.TestCase):
    def test_candidate_delta(self):
        old = (ROOT / "config/truekeys-swingers-rc7.ini").read_text(encoding="utf-8")
        new = (ROOT / "config/truekeys-swingers-rc8.ini").read_text(encoding="utf-8")
        header, body = new.split("\n", 1)
        self.assertTrue(header.startswith("# Trukey v1.5 Candidate R49:"))
        previous_body = old.split("\n", 1)[1]
        self.assertTrue(body.startswith(previous_body))
        extra = body[len(previous_body):].strip().splitlines()
        self.assertEqual(extra, [
            "[r49_armed_shove : -]",
            "# Trial only on explicit fresh SHOVE without competing hints; not a confirmed door token.",
            "V = tap(0-100):key:F23  # RC8 trial native light attack pulse",
            "Mouse1 =", "N =",
        ])
        self.assertIn("overlay_key = F4", body.splitlines())

    def test_trial_is_narrow(self):
        source = (ROOT / "crates/controls/src/lib.rs").read_text(encoding="utf-8")
        guard = source.split("let r49_armed_shove =", 1)[1].split(";", 1)[0]
        for term in ['has_section("r49_armed_shove")', "r27_weapon", "recognized_melee",
                     "!aim", "!hand_changed", "!grapple_active", "!carried_item", "!carry_hint",
                     "!phone_here", "!wheel_key", "watch_interactions", "combat_context",
                     "!k.r25_throw.precision()", "!k.r26_session.recovery", "r49_shove_hint(now)"]:
            self.assertIn(term, guard)
        self.assertIn("context_attack || r49_armed_shove", source)
        self.assertIn('if r49_armed_shove { layers.push(String::from("r49_armed_shove")); }', source)

if __name__ == "__main__":
    unittest.main()
