"""Release text from CHANGELOG.md and CHANGELOG.en.md (the style of all Hiarni repos).

Per language: the main points of the version as "* " lines, below them the fixes block
(<details>) unchanged, then how to install; at the end the links to README and changelog.
Fails when the version is missing or German and English do not match (number of main points,
number of fix rows).

  python scripts/release-notes.py <version> <out.md> [<repository URL>]

The repository is private: jsDelivr cannot read it, so the buttons of the fixes block point to
<repository URL>/raw/main/docs/badges/ (the changelogs use the relative path).
"""
import re
import sys

ROOT = __file__.replace("\\", "/").rsplit("/", 2)[0]
FLAG_DE = "<img src='https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1e9-1f1ea.svg' width='18' alt='DE'>"
FLAG_GB = "<img src='https://cdn.jsdelivr.net/gh/twitter/twemoji@14.0.2/assets/svg/1f1ec-1f1e7.svg' width='18' alt='GB'>"

INSTALL_DE = ("**Installer:** `GimboStats-Setup-…-x64.exe` herunterladen und starten (installiert für dein Konto, ohne "
              "Administratorrechte; auch per `winget install Hiarni.GimboStats`). "
              "**Portable:** `GimboStats-…-x64.zip` entpacken und `GimboStats.exe` direkt starten. Für CPU-Temperatur und alle Sensoren: Einstellungen > Allgemein > **Als Administrator starten**, "
              "am besten mit einer Kopie in `C:\\Program Files\\Gimbo Stats` (siehe README). "
              "Gimbo Stats hieß bis 2.3.5 Windows Stats: der erste Start übernimmt Einstellungen, Statistik und Autostart. "
              "`WindowsStats-…-x64.zip` ist nur für das Update aus einer installierten Windows Stats 2.x gedacht.")
INSTALL_EN = ("**Installer:** download and run `GimboStats-Setup-…-x64.exe` (installs for your account, no administrator "
              "rights; also with `winget install Hiarni.GimboStats`). "
              "**Portable:** unzip `GimboStats-…-x64.zip` and run `GimboStats.exe` directly. For the CPU temperature and all sensors: Settings > General > **Run as administrator**, best with a "
              "copy in `C:\\Program Files\\Gimbo Stats` (see the README). "
              "Gimbo Stats was called Windows Stats up to 2.3.5: its first start takes over the settings, statistics and autostart. "
              "`WindowsStats-…-x64.zip` is only meant for the update from an installed Windows Stats 2.x.")


def section(path, version, badges):
    text = open(f"{ROOT}/{path}", encoding="utf-8").read()
    m = re.search(rf"^## {re.escape(version)}\n(.*?)(?=^## |\Z)", text, re.S | re.M)
    if not m:
        sys.exit(f"{version} is missing in {path}")
    body = m.group(1)
    head = body.split("<details>")[0]
    points = [line[2:] for line in head.splitlines() if line.startswith("- ")]
    fixes = re.search(r"<details>.*?</details>", body, re.S)
    block = fixes.group(0).replace('src="docs/badges/', f'src="{badges}') if fixes else ""
    return points, block


def main():
    version, out = sys.argv[1], sys.argv[2]
    repo = sys.argv[3] if len(sys.argv) > 3 else "https://github.com/Hiarni/Gimbo-Stats"
    badges = f"{repo}/raw/main/docs/badges/"
    de, de_fix = section("CHANGELOG.md", version, badges)
    en, en_fix = section("CHANGELOG.en.md", version, badges)
    if not de or len(de) != len(en):
        sys.exit(f"main points of {version}: {len(de)} German, {len(en)} English")
    if de_fix.count("\n| <") != en_fix.count("\n| <"):
        sys.exit(f"fix rows of {version} differ between German and English")
    blob = f"{repo}/blob/main"
    lines = [f"### {FLAG_DE} Deutsch", ""]
    lines += [f"* {p}" for p in de] + [""]
    lines += [de_fix, ""] if de_fix else []
    lines += [INSTALL_DE, "", f"### {FLAG_GB} English", ""]
    lines += [f"* {p}" for p in en] + [""]
    lines += [en_fix, ""] if en_fix else []
    lines += [INSTALL_EN, "", "---", ""]
    lines.append(f"{FLAG_DE} [Einrichtung]({blob}/README.md) · [Alle Änderungen]({blob}/CHANGELOG.md) &nbsp;·&nbsp; "
                 f"{FLAG_GB} [Setup]({blob}/README.en.md) · [Changelog]({blob}/CHANGELOG.en.md)")
    with open(out, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    print(f"{version}: {len(de)} main points, {de_fix.count(chr(10) + '| <')} fixes per language")


if __name__ == "__main__":
    main()
