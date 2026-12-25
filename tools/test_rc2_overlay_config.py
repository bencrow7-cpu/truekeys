import re
import unittest
from pathlib import Path

BASE = Path(__file__).resolve().parents[1] / "config"
class OverlayConfigTests(unittest.TestCase):
    def test_only_overlay_and_native_aim_alias_change(self):
        old = (BASE / "truekeys-custom-v1.5-candidate-r35.ini").read_text().splitlines()[1:]
        new = (BASE / "truekeys-swingers-rc2.ini").read_text().splitlines()[1:]
        old = [re.sub(r"\bF4\b", "NumDecimal", line) for line in old]
        new = [line for line in new if line not in [
            "# F4 is VISE Menu's native hotkey; use F4 to enter/leave Trukey overlay handoff.",
            "overlay_key = F4"]]
        self.assertEqual(old, new)

    def test_f4_exclusive_and_cleared_keys_unchanged(self):
        text = (BASE / "truekeys-swingers-rc2.ini").read_text()
        active = "\n".join(line.split("#", 1)[0].strip() for line in text.splitlines())
        self.assertEqual(re.findall(r"\bF4\b", active), ["F4"])
        self.assertNotRegex(active, r"\bF(?:2|3|7)\b")
        self.assertEqual(len(re.findall(r"^NumDecimal\s*=\s*AIM\s*$", active, re.M)), 1)

if __name__ == "__main__":
    unittest.main()
