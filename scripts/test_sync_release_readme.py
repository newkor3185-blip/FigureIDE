import re
import unittest
from pathlib import Path

from sync_release_readme import BASE, VERSION, assets, render, stable_version


class ReleaseSync(unittest.TestCase):
    def setUp(self):
        self.text = Path("README.md").read_text(encoding="utf-8")
        self.old = re.search(r"Download (" + VERSION + r")</strong>", self.text)[1]
        self.new = f"v{int(self.old[1:].split('.')[0]) + 1}.10.2"
        self.release = dict(
            draft=False, prerelease=False, tag_name="figureide-" + self.new,
            assets=[dict(name=name, state="uploaded", size=10, browser_download_url=url)
                    for name, url in assets(self.new).items()],
        )

    def test_update_and_repeat(self):
        text = self.text + f"\nHistorical note for {self.old}\n"
        updated = render(text, stable_version(self.release))
        self.assertEqual(updated, render(updated, self.new))
        self.assertIn(f"Historical note for {self.old}", updated)
        self.assertIn(f"{BASE}/tag/figureide-{self.new}", updated)
        self.assertIn(f"Download {self.new}</strong>", updated)
        self.assertIn(f"[Verify {self.new} checksums]", updated)
        for name, url in assets(self.new).items():
            self.assertEqual(updated.count(url), 2 if name == "SHA256SUMS" else 1)
        with self.assertRaises(ValueError):
            render(updated, self.old)

    def test_current_release_checksum_label_migration(self):
        label = f"[Verify {self.old} checksums]"
        legacy = self.text.replace(label, "[Verify checksums]")
        updated = render(legacy, self.old)
        self.assertEqual(updated, legacy.replace("[Verify checksums]", label))
        self.assertEqual(render(updated, self.old), updated)
        with self.assertRaises(ValueError):
            render(updated.replace(label, "[Verify v0.0.0 checksums]"), self.new)

    def test_invalid_release(self):
        for change in [dict(draft=True), dict(prerelease=True), dict(tag_name="other-v1.0.0"),
                       dict(tag_name="figureide-v1.0.0-beta.1"), dict(assets=self.release["assets"][:-1])]:
            with self.assertRaises(ValueError):
                stable_version(self.release | change)
        for field, value in [("size", 0), ("state", "open"), ("browser_download_url", "https://example.org")]:
            with self.assertRaises(ValueError):
                release = self.release.copy()
                release["assets"] = [self.release["assets"][0] | {field: value}] + self.release["assets"][1:]
                stable_version(release)

    def test_template_drift(self):
        for text in [self.text.replace("SHA256SUMS)", "x)", 1), self.text * 2,
                     self.text.replace("Windows-x64.zip", "wrong.zip")]:
            with self.assertRaises(ValueError):
                render(text, self.new)


if __name__ == "__main__":
    unittest.main()
