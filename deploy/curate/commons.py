import argparse
import hashlib
import html
import json
import re
import time
from collections import Counter
from datetime import UTC, datetime
from pathlib import Path
from urllib.parse import urlencode, urlsplit
from urllib.request import Request, urlopen

api = "https://commons.wikimedia.org/w/api.php"
formats = {
    "image/jpeg": "jpg",
    "image/webp": "webp",
    "image/png": "png",
    "image/svg+xml": "svg",
}
series = {
    "posters": ("studio-graphic-design", "Contemporary posters", "posters"),
    "music": ("concert-gig-posters", "Music posters", "music"),
    "festivals": ("cultural-festival-posters", "Event posters", "festival"),
    "exhibitions": ("event-exhibition-posters", "Exhibition posters", "exhibition"),
    "type": ("raster-type-samples", "Type specimens", "typography"),
    "identity": ("open-brand-systems", "Visual identity", "identity"),
    "graphics": ("flat-vector-design", "Digital illustration", "illustration"),
    "diagrams": ("systems-infographics", "Information design", "infographics"),
}
skip = re.compile(
    r"\b(?:screenshot|selfie|photograph|trademark|logo|flag|arms|fair use|"
    r"missing permission|delete|disputed|copyright violation|no source|"
    r"nude|nudity|erotic|pornographic|violence|violent|war|weapons?|"
    r"murder|gore|children|political|military|propaganda|election)\b",
    re.IGNORECASE,
)


def timestamp(value):
    date = datetime.fromisoformat(value)
    if date.tzinfo is None:
        date = date.replace(tzinfo=UTC)
    return date.astimezone(UTC).strftime("%Y-%m-%dT%H:%M:%SZ")


def candidate(page, name, earliest):
    info = (page.get("imageinfo") or [{}])[0]
    kind = formats.get(info.get("mime"))
    url, src = info.get("descriptionurl", ""), info.get("url", "")
    if not kind or not url.startswith("https://commons.wikimedia.org/wiki/File:"):
        return
    if not src.startswith("https://upload.wikimedia.org/wikipedia/commons/"):
        return
    if any(
        not part.startswith("utm_") for part in urlsplit(src).query.split("&") if part
    ):
        return
    src = src.partition("?")[0]
    if urlsplit(url).query or not 0 < info["size"] <= 22_000_000:
        return
    w, h = info["width"], info["height"]
    if not 0 < max(w, h) <= 3 * min(w, h):
        return
    if kind != "svg" and (min(w, h) < 340 or max(w, h) < 760):
        return
    fields = info.get("extmetadata", {})

    def value(key):
        raw = fields.get(key, {}).get("value", "")
        return " ".join(html.unescape(re.sub(r"<[^>]+>", " ", str(raw))).split())

    if value("Credit") != "Own work" or value("Restrictions") or value("Permission"):
        return
    year = re.search(r"\b(20[0-9]{2})\b", value("DateTimeOriginal"))
    if not year or not earliest <= int(year[1]) <= datetime.now(UTC).year:
        return
    label = value("LicenseShortName")
    terms = value("LicenseUrl").removesuffix("/").replace("http://", "https://", 1)
    if label in ("CC0", "CC0 1.0"):
        if terms != "https://creativecommons.org/publicdomain/zero/1.0":
            return
        label = "CC0"
    else:
        match = re.fullmatch(r"CC (BY(?:-SA)?) (4\.0|3\.0|2\.5|2\.0)", label)
        if (
            not match
            or terms
            != "https://creativecommons.org/licenses/"
            + "/".join(match.groups()).lower()
        ):
            return
    maker = value("Artist")
    title = page["title"].removeprefix("File:").rsplit(".", 1)[0].replace("_", " ")
    byline = value("Attribution") or maker
    if not 4 <= len(title) <= 200 or not 2 <= len(maker) <= 200 or len(byline) > 320:
        return
    if re.search(
        r"@|https?://|\b(?:unknown|anonymous)\b", maker + " " + byline, re.IGNORECASE
    ):
        return
    if skip.search(" ".join([title, value("ImageDescription"), value("Categories")])):
        return
    if not re.fullmatch("[a-f0-9]{40}", info.get("sha1", "")):
        return
    board, section, tag = series[name]
    return {
        "title": title,
        "maker": maker,
        "year": year[1],
        "source": "Wikimedia Commons",
        "url": url,
        "src": src,
        "format": kind,
        "license": label,
        "license_url": terms + "/",
        "credit": byline,
        "evidence": (
            f"Commons page {page['pageid']} revision {page['lastrevid']}, "
            f"file {info['timestamp']}. Credit: Own work. LicenseShortName: "
            f"{label}. LicenseUrl: {terms}. Artist: {maker}."
        ),
        "source_sha1": info["sha1"],
        "section": section,
        "board": board,
        "tags": ["contemporary", "graphic design", tag],
    }


def discover(args):
    if args.out.exists() or args.pages < 1 or args.per_maker < 1 or args.interval < 1:
        raise ValueError("Choose a new output file and positive limits")
    through = timestamp(args.before or datetime.now(UTC).isoformat())
    args.cache.mkdir(parents=True, exist_ok=True)
    found, counts = {}, Counter()
    last = 0
    for category in args.category:
        params = {
            "action": "query",
            "format": "json",
            "formatversion": 2,
            "maxlag": 5,
            "generator": "categorymembers",
            "gcmtitle": "Category:" + category.removeprefix("Category:"),
            "gcmnamespace": 6,
            "gcmlimit": 40,
            "gcmsort": "timestamp",
            "gcmdir": "desc",
            "gcmstart": through,
            "prop": "info|imageinfo",
            "iiprop": "url|size|mime|extmetadata|timestamp|sha1",
            "iiextmetadatalanguage": "en",
        }
        if args.after:
            params["gcmend"] = timestamp(args.after)
        for _ in range(args.pages):
            uri = api + "?" + urlencode(params)
            path = args.cache / (hashlib.sha256(uri.encode()).hexdigest() + ".json")
            if not path.exists():
                time.sleep(max(0, last + args.interval - time.monotonic()))
                request = Request(
                    uri,
                    headers={
                        "User-Agent": "Pour/1.0 (https://github.com/wlkr-si/pour)"
                    },
                )
                with urlopen(request, timeout=45) as response:
                    data = json.loads(response.read(8_000_000))
                last = time.monotonic()
                if data.get("error") or data.get("warnings"):
                    raise ValueError(data.get("error") or data["warnings"])
                tmp = path.with_suffix(".part")
                tmp.write_text(json.dumps(data, ensure_ascii=False))
                tmp.replace(path)
            else:
                data = json.loads(path.read_bytes())
            for page in data.get("query", {}).get("pages", []):
                row = candidate(page, args.series, args.since_year)
                if not row or row["url"] in found:
                    continue
                key = row["maker"].casefold()
                if counts[key] >= args.per_maker:
                    continue
                found[row["url"]] = row
                counts[key] += 1
            if "continue" not in data:
                break
            params.update(data["continue"])
    with args.out.open("x", encoding="utf-8") as stream:
        for row in found.values():
            stream.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(
        json.dumps(
            {"discovered": len(found), "makers": len(counts), "through": through}
        )
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(
        description="Shortlist self-released design from selected Commons categories"
    )
    parser.add_argument("--series", choices=series, required=True)
    parser.add_argument("--category", action="append", required=True)
    parser.add_argument("--after")
    parser.add_argument("--before")
    parser.add_argument("--since-year", type=int, default=2010)
    parser.add_argument("--interval", type=float, default=2)
    parser.add_argument("--pages", type=int, default=3)
    parser.add_argument("--per-maker", type=int, default=6)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--cache", type=Path, default=Path("commons"))
    discover(parser.parse_args())
