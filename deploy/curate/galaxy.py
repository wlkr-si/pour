import argparse
import hashlib
import json
import re
import tarfile
from collections import Counter
from pathlib import Path

from collect import derive

revision = "adbd2adde0a299a3956ea288fb444ec01891ca41"
archive = "1185545d18507404af8037fbac09eaf3b2f8071090d8a7eb8934a80627dab4da"
license_hash = "7feadcd7a611d37a4546c99f63a162bdf65656137828ebcba92e57dccfa368a4"
root = "https://github.com/uiverse-io/galaxy/blob/" + revision + "/"
categories = {
    "Patterns": ("ui-pattern", "Pattern"),
    "Cards": ("ui-card", "Card"),
    "Forms": ("ui-form", "Form"),
    "Inputs": ("ui-input", "Input"),
    "Notifications": ("ui-input", "Notification"),
    "Checkboxes": ("ui-switch", "Checkbox"),
    "Radio-buttons": ("ui-switch", "Radio group"),
    "Toggle-switches": ("ui-switch", "Switch"),
    "Buttons": ("ui-action", "Button"),
    "Tooltips": ("ui-action", "Tooltip"),
    "loaders": ("ui-loading", "Loading indicator"),
}
unsafe = re.compile(
    r"<\s*(?:script|base|link|meta|img|image|audio|video|source|track|canvas|iframe|frame|embed|object|foreignobject|style\s+[^>]*src|math)\b"
    r"|(?:href|src|action|formaction|autofocus|contenteditable|on\w+)\s*=|@import|@font-face|url\s*\((?!\s*['\"]?#)|data:|javascript:",
    re.IGNORECASE,
)
brands = re.compile(
    r"\b(?:logo|brand|facebook|whatsapp|telegram|reddit|discord|github|gitlab|windows|spotify|twitter|instagram|pinterest|tiktok|youtube|amazon|google|chrome|visa|mastercard|linkedin|paypal|apple|microsoft|twitch|slack|figma|nike|netflix|batman|pokemon|pokeball|star wars|marvel|sonic|pikachu|mario|spongebob|naruto|totoro|disney|minecraft|rick and morty|guns?|weapons?|casino|gambling|drugs?|hentai|porn)\b",
    re.IGNORECASE,
)
tag = re.compile(r"[a-z][a-z -]{1,24}$")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def entries(file):
    if sha(file.read_bytes()) != archive:
        raise ValueError("Review this archive before changing the pin")
    with tarfile.open(file) as package:
        license_text = package.extractfile("galaxy-" + revision + "/LICENSE").read()
        if sha(license_text) != license_hash:
            raise ValueError("License changed")
        for member in package:
            parts = member.name.split("/")
            if not member.isfile() or len(parts) != 3 or member.size > 85000:
                continue
            _, kind, name = parts
            match = re.fullmatch(r"([a-zA-Z0-9_.-]+)_([a-z0-9-]+)\.html", name)
            if not match or kind not in categories:
                continue
            raw = package.extractfile(member).read()
            markup = raw.decode()
            header = re.search(r"From Uiverse\.io by (\S+)\s+- Tags: ([^\n*]+)", markup)
            if not header or header[1] != match[1] or "<style>" not in markup:
                continue
            if unsafe.search(markup) or brands.search(markup):
                continue
            tags = [t.strip() for t in header[2].lower().split(",")]
            tags = [
                t
                for t in tags
                if tag.fullmatch(t)
                and t
                not in {
                    "css",
                    "css only",
                    "html",
                    "animated",
                    "animation",
                    "hover",
                    "simple",
                    "uiverse",
                }
            ]
            board, label = categories[kind]
            url = root + kind + "/" + name
            key = sha(url.encode())[:24]
            terms = root + "LICENSE"
            yield (
                {
                    "id": key,
                    "title": label,
                    "maker": match[1],
                    "section": kind.replace("-", " ").capitalize(),
                    "board": board,
                    "source": "Uiverse",
                    "url": url,
                    "src": "https://raw.githubusercontent.com/uiverse-io/galaxy/"
                    + revision
                    + "/"
                    + kind
                    + "/"
                    + name,
                    "tags": list(
                        dict.fromkeys(["interface", "css", label.lower()] + tags[:6])
                    ),
                    "license": "MIT",
                    "license_url": terms,
                    "credit": " ".join(license_text.decode().split()),
                    "evidence": terms + " · " + sha(raw),
                    "changes": "Still rendered by Pour from the original HTML and CSS on a neutral background, converted to WebP.",
                },
                markup,
            )


def main():
    parser = argparse.ArgumentParser(
        description="Prepare or ingest stills from a pinned Uiverse source archive"
    )
    parser.add_argument("action", choices=["prepare", "ingest"])
    parser.add_argument("package", type=Path)
    parser.add_argument("path", type=Path)
    args = parser.parse_args()
    rows = sorted(entries(args.package), key=lambda pair: pair[0]["id"])
    if args.action == "prepare":
        with args.path.open("x", encoding="utf-8") as writer:
            for row, markup in rows:
                writer.write(
                    json.dumps(
                        {
                            "id": row["id"],
                            "pattern": row["board"] == "ui-pattern",
                            "html": markup,
                        }
                    )
                    + "\n"
                )
        print(json.dumps(Counter(row["board"] for row, _ in rows)))
        return
    for folder in ["output", "receipts"]:
        Path(folder).mkdir(exist_ok=True)
    result = Counter()
    for row, _ in rows:
        key = row["id"]
        image = args.path / (key + ".png")
        if not image.is_file() or not image.with_suffix(".json").is_file():
            continue
        if Path("receipts", key + ".json").exists():
            result["already in archive"] += 1
            continue
        details = json.loads(image.with_suffix(".json").read_bytes())
        data = image.read_bytes()
        if sha(data) != details["sha256"]:
            raise ValueError("Changed output for " + key)
        label = row["title"]
        words = " ".join(details["label"].split())
        if (
            3 <= len(words) <= 45
            and words.lower() not in ["button", "text", "click me", label.lower()]
            and not re.search(r"[@<>:/{\\}]|\d{5}", words)
        ):
            row["title"] += " · " + words
        else:
            cue = next((t for t in row["tags"][3:] if label.lower() not in t), "")
            row["title"] = (
                (cue.capitalize() + " " + label.lower())
                if cue
                else label + " by " + row["maker"]
            )
        if brands.search(row["title"]):
            continue
        try:
            result[derive(row, data)] += 1
        except ValueError as error:
            result[str(error)] += 1
    print(json.dumps(result))


if __name__ == "__main__":
    main()
