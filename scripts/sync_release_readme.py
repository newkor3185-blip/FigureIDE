"""Refresh only the FigureIDE README's stable download references."""
import json
import re
import sys
from pathlib import Path

BASE = "https://github.com/newkor3185-blip/FigureIDE/releases"
VERSION = r"v[0-9]+\.[0-9]+\.[0-9]+"
PACKAGES = ("Windows-x64.zip", "macOS-AppleSilicon.zip", "macOS-Intel.zip", "Linux-x86_64.tar.gz")


def assets(version):
    tag = "figureide-" + version
    names = [f"FigureIDE-{version}-{suffix}" for suffix in PACKAGES] + ["SHA256SUMS"]
    return {name: f"{BASE}/download/{tag}/{name}" for name in names}


def stable_version(release):
    tag = release["tag_name"]
    if (release["draft"] is not False or release["prerelease"] is not False
            or not re.fullmatch("figureide-" + VERSION, tag)):
        raise ValueError("Expected a published stable FigureIDE release")
    version = tag.removeprefix("figureide-")
    uploaded = {a["name"]: a["browser_download_url"] for a in release["assets"]
                if a["state"] == "uploaded" and a["size"] > 0}
    for name, url in assets(version).items():
        if uploaded.get(name) != url:
            raise ValueError(f"Missing or unexpected asset: {name}")
    return version


def number(version):
    return tuple(map(int, version[1:].split(".")))


def render(text, version):
    matches = re.findall(r"<strong>Download (" + VERSION + r")</strong>", text)
    if len(matches) != 1:
        raise ValueError("Expected exactly one versioned download heading")
    old = matches[0]
    if number(version) < number(old):
        raise ValueError("Refusing to roll back the README")
    replacements = {
        f"<strong>Download {old}</strong>": f"<strong>Download {version}</strong>",
    }
    checksum_url = assets(old)["SHA256SUMS"]
    label = f"Verify {old} checksums"
    if f"[Verify checksums]({checksum_url})" in text:
        label = "Verify checksums"
    replacements[f"[{label}]({checksum_url})"] = f"[Verify {version} checksums]({checksum_url})"
    previous_notes = f"{BASE}/tag/figureide-{old}"
    local_notes = f"docs/releases/figureide-{old}.md"
    if f"[What's new in {old}]({local_notes})" in text:
        previous_notes = local_notes
    replacements[f"[What's new in {old}]({previous_notes})"] = (
        f"[What's new in {version}]({BASE}/tag/figureide-{version})"
    )
    for before, after in zip(assets(old).values(), assets(version).values(), strict=True):
        replacements[f"({before})"] = f"({after})"
    for before, after in replacements.items():
        count = 2 if before == f"({checksum_url})" else 1
        if text.count(before) != count:
            raise ValueError(f"Unexpected README structure near {before}")
        text = text.replace(before, after)
    if text.count(BASE + "/download/") != len(PACKAGES) + 2:
        raise ValueError("Unexpected number of release links")
    return text


if __name__ == "__main__":
    version = stable_version(json.loads(Path(sys.argv[1]).read_bytes()))
    path = Path("README.md")
    original = path.read_bytes()
    updated = render(original.decode("utf-8"), version)
    if render(updated, version) != updated:
        raise ValueError("README synchronization is not idempotent")
    if original != updated.encode("utf-8"):
        path.write_bytes(updated.encode("utf-8"))
    print(version)
