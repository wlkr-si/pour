import argparse
import asyncio
import collections
import hashlib
import html
import json
import re
from datetime import UTC, datetime
from pathlib import Path
from urllib.parse import urlsplit

import aiohttp

api = "https://wordpress.org/photos/wp-json/wp/v2/photos"
series = {
    "pattern": (9, "Surface rhythm", "pattern"),
    "interior": (224, "Rooms and light", "interior"),
    "object": (449, "Object photography", "objects"),
    "technology": (11, "Physical interfaces", "technology"),
    "food": (7, "Food styling", "food"),
    "transport": (179, "Transport design", "transport"),
    "fashion": (6, "Fashion details", "fashion"),
    "craft": (4, "Contemporary craft", "craft"),
    "building": (3, "Architecture", "architecture"),
    "field": (8, "Landscape", "nature"),
}
exclude = re.compile(
    r"\b(?:selfie|passport|license plate|number plate|identity card|"
    r"portrait|headshot|self portrait|company logo|watermark|credit card|"
    r"advertisement|close.up of (?:a |an )?(?:child|baby|man|woman)|"
    r"QR code|mural|graffiti|war memorial|funeral|cemetery|carcass|"
    r"swastika|sculpture|doll|human remains|cigarette|hunting|rifle|"
    r"screenshot|merchandise|motor accident|bodies|blood|nude|naked)\b",
    re.IGNORECASE,
)


def clean(value):
    return " ".join(html.unescape(re.sub("<[^>]*>", " ", str(value))).split())


def candidate(post, category):
    category_id, section, tag = series[category]
    link = post["link"]
    slug = post["slug"]
    if (
        not re.fullmatch("[a-z0-9-]+", slug)
        or link != f"https://wordpress.org/photos/photo/{slug}/"
    ):
        return
    if category_id not in post.get("photo-categories", []):
        return
    embedded = post.get("_embedded", {})
    media = (embedded.get("wp:featuredmedia") or [{}])[0]
    maker = clean((embedded.get("author") or [{}])[0].get("name", ""))
    if not maker or "@" in maker or len(maker) > 100:
        return
    description = clean(post["content"]["rendered"])
    if not description:
        description = clean(post["title"]["rendered"])
    terms = [
        clean(term["name"]).lower()
        for group in embedded.get("wp:term", [])
        for term in group
        if term.get("taxonomy") == "photo_tag" and len(term["name"]) <= 36
    ]
    if (
        len(description) < 8
        or exclude.search(description + " " + " ".join(terms))
        or re.search(r"https?://|@", description)
    ):
        return
    title = re.split(r"(?<=[.!?])\s+", description)[0].strip().rstrip(".")
    if len(title) > 124:
        title = title[:120].rsplit(" ", 1)[0].rstrip(",. ") + "…"
    sizes = media.get("media_details", {}).get("sizes", {})
    rendition = sizes.get("1536x1536") or sizes.get("large") or sizes.get("full") or {}
    src = rendition.get("source_url", "")
    w, h = rendition.get("width", 0), rendition.get("height", 0)
    url = urlsplit(src)
    if (
        url.scheme != "https"
        or url.netloc != "pd.w.org"
        or not re.search(r"\.(?:jpg|jpeg|png|webp)$", url.path, re.IGNORECASE)
    ):
        return
    if min(w, h) < 540 or max(w, h) < 900 or max(w, h) > min(w, h) * 2.75:
        return
    return {
        "title": title,
        "maker": maker,
        "source": "WordPress Photo Directory",
        "url": link,
        "src": src,
        "year": "Published " + post["date"][:4],
        "license": "CC0",
        "license_url": "https://creativecommons.org/publicdomain/zero/1.0/",
        "evidence": f"Photo {post['id']} published {post['date']} via {api}. Directory submission terms https://wordpress.org/photos/guidelines/ require CC0.",
        "section": section,
        "board": "photo-" + category,
        "tags": list(dict.fromkeys(["photography", "contemporary", tag, *terms]))[:10],
    }


async def discover(args):
    args.cache.mkdir(parents=True, exist_ok=True)
    if args.out.exists():
        raise FileExistsError("Choose a new candidate file")
    through = args.before or datetime.now(UTC).strftime("%Y-%m-%dT%H:%M:%S")
    found = {}
    pages = 0
    async with aiohttp.ClientSession(
        headers={
            "User-Agent": "Pour/1.0 (https://pour.sh/rights; public design library)"
        },
        timeout=aiohttp.ClientTimeout(total=60),
    ) as client:
        for name in args.series or ["pattern", "interior", "object", "technology"]:
            accepted = 0
            for page in range(1, args.pages + 1):
                params = {
                    "photo-categories": series[name][0],
                    "page": page,
                    "per_page": 50,
                    "before": through,
                    "orderby": "id",
                    "order": "desc",
                    "_embed": "1",
                    "_fields": "author,id,link,date,slug,title,content,photo-categories,_links,_embedded",
                }
                if args.after:
                    params["after"] = args.after
                key = hashlib.sha256(
                    json.dumps(params, sort_keys=True).encode()
                ).hexdigest()
                path = args.cache / (key + ".json")
                if path.exists():
                    info = json.loads(path.read_bytes())
                else:
                    if pages:
                        await asyncio.sleep(args.interval)
                    async with client.get(
                        api, params=params, allow_redirects=False
                    ) as res:
                        if res.status != 200:
                            raise RuntimeError(
                                f"Directory stopped with HTTP {res.status} at {name} page {page}"
                            )
                        posts = await res.json()
                        info = {
                            "candidates": [
                                row for post in posts if (row := candidate(post, name))
                            ],
                            "pages": int(res.headers["X-WP-TotalPages"]),
                        }
                    pages += 1
                    tmp = path.with_suffix(".part")
                    tmp.write_text(json.dumps(info, ensure_ascii=False))
                    tmp.replace(path)
                for row in info["candidates"]:
                    if row["url"] not in found:
                        found[row["url"]] = row
                        accepted += 1
                if page >= info["pages"]:
                    break
            print(
                json.dumps({"series": name, "received": accepted, "through": through}),
                flush=True,
            )
    counts = collections.Counter()
    urls = sorted(found, key=lambda url: hashlib.sha256(url.encode()).digest())
    with args.out.open("x") as dest:
        for url in urls:
            row = found[url]
            maker = row["maker"].casefold()
            if counts[maker] >= args.per_maker:
                continue
            counts[maker] += 1
            dest.write(json.dumps(row, ensure_ascii=False) + "\n")
    print(
        json.dumps(
            {
                "discovered": sum(counts.values()),
                "makers": len(counts),
                "through": through,
            }
        )
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(
        description="Propose credited CC0 photographs for review from the WordPress Photo Directory"
    )
    parser.add_argument("--series", choices=series, action="append")
    parser.add_argument("--after", help="Publication time, ISO 8601")
    parser.add_argument(
        "--before", help="Exclusive publication time for this reproducible batch"
    )
    parser.add_argument("--interval", type=float, default=2)
    parser.add_argument("--pages", type=int, default=3)
    parser.add_argument("--per-maker", type=int, default=12)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--cache", type=Path, default=Path("directory"))
    options = parser.parse_args()
    if (
        options.interval < 1
        or not 1 <= options.pages <= 200
        or not 1 <= options.per_maker <= 80
    ):
        parser.error(
            "Use at least a second between requests, 1–200 pages and 1–80 images per maker"
        )
    asyncio.run(discover(options))
