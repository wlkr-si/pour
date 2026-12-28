import argparse
import hashlib
import json
import re
import time
from collections import Counter, defaultdict, deque
from pathlib import Path
from urllib.parse import urlsplit


def records(path):
    with path.open(encoding="utf-8") as stream:
        for line in stream:
            yield json.loads(line)


def source_key(url):
    address, _, query = url.split("#", 1)[0].partition("?")
    s = urlsplit(address)
    fields = []
    for field in query.split("&"):
        name = field.partition("=")[0].lower()
        if field and not name.startswith("utm_") and name not in ("fbclid", "gclid"):
            fields.append(field)
    host = s.netloc.lower().removesuffix(":80" if s.scheme == "http" else ":443")
    if host.count(".") > 1:
        host = host.removeprefix("www.")
    key = host + "/" + s.path[1:].removesuffix("/")
    return hashlib.sha256((key + "?" + "&".join(sorted(fields))).encode()).hexdigest()


def reviewed(row, hosts):
    for k in ("url", "src", "license_url"):
        link = urlsplit(row[k])
        if (
            link.scheme != "https"
            or not link.hostname
            or link.username
            or link.password
        ):
            return False
    if urlsplit(row["url"]).hostname not in hosts:
        return False
    if not all(
        str(row.get(k) or "").strip()
        for k in ("source", "title", "evidence", "license")
    ):
        return False
    license = row["license"]
    link = row["license_url"].removesuffix("/deed.en").removesuffix("/")
    if link not in hosts[urlsplit(row["url"]).hostname]:
        return False
    if license == "Public domain":
        return row["license_url"].removesuffix("/") in {
            "https://www.nypl.org/research/collections/digital-collections/public-domain",
            "https://www.nga.gov/artworks/free-images-and-open-access",
            "https://creativecommons.org/publicdomain/mark/1.0",
            "https://creativecommons.org/share-your-work/public-domain/pdm",
            "https://guides.loc.gov/p-and-p-rights-and-restrictions",
            "https://www.copyright.gov/title17/92chap1.html#105",
            "https://www.digitalcommonwealth.org/about/rights",
        }
    if license == "MIT":
        repo = "https://github.com/uiverse-io/galaxy/blob/adbd2adde0a299a3956ea288fb444ec01891ca41/"
        name = row["url"].split("/")[-1]
        return (
            row["source"] == "Uiverse"
            and link == repo + "LICENSE"
            and row["url"].startswith(repo)
            and name.startswith(row.get("maker", "") + "_")
            and name.endswith(".html")
            and hashlib.sha256(row.get("credit", "").encode()).hexdigest()
            == "442792ba5224f02ee7b7afc1c7d00d0b154a2ca4a7d35c4b847f984740d6ffec"
        )
    if license in ("CC0", "CC0 1.0"):
        return link == "https://creativecommons.org/publicdomain/zero/1.0"
    maker = (row.get("maker") or "").strip().lower()
    if maker in ("", "unknown", "anonymous", "n/a", "unknown author", "unknown artist"):
        return False
    match = re.fullmatch(r"CC (BY(?:-SA)?) ([1-4]\.0|2\.5)(?: ([A-Z]{2,3}))?", license)
    return bool(
        match
        and link
        == "https://creativecommons.org/licenses/"
        + "/".join(part.lower() for part in match.groups() if part)
    )


def neighbors(path, names):
    result = defaultdict(set)
    for row in records(path):
        a = row["id"]
        for b, _ in row["matches"]:
            if a in names and b in names:
                result[a].add(b)
                result[b].add(a)
    return result


class Screening:
    def __init__(self, plan, prior, matches, decisions):
        latest = {d["id"]: d for d in decisions}
        blocked = [d for d in latest.values() if d["status"] == "hidden"]
        self.removed = {d["hash"] for d in blocked}
        self.hashes = set(prior.get("baseline", [])) | self.removed
        self.urls = set(prior.get("baseline_sources", [])) | {
            d["source_key"] for d in blocked
        }
        self.originals = set(prior.get("baseline_raw", []))
        self.excluded = set(plan.get("exclude", []))
        self.matches = matches
        self.seen = set(prior.get("baseline", []))
        self.parts = defaultdict(set)
        for value in prior.get("prior_dhash", []):
            self.remember(int(value, 16))

        if blocked:
            withheld = {d["source_key"] for d in blocked if d["source_key"]}
            for path in Path("receipts").glob("*.json"):
                row = json.loads(path.read_bytes())
                if row["hash"] in self.removed or source_key(row["url"]) in withheld:
                    self.seen.add(row["id"])
                    self.excluded.add(row["id"])
                    self.originals.add(row["raw"])
                    self.remember(int(row["dhash"], 16))

    def remember(self, bits):
        for start in range(0, 64, 16):
            self.parts[start, bits >> start & 65535].add(bits)

    def duplicate(self, row):
        key = source_key(row["url"])
        name = row["id"]
        if name in self.excluded:
            return "curator"
        if (
            row["hash"] in self.hashes
            or key in self.urls
            or row["raw"] in self.originals
        ):
            return "reserved or withdrawn"
        if self.matches.get(name, set()) & self.seen:
            return "visual match"
        bits = int(row["dhash"], 16)
        for start in range(0, 64, 16):
            if any(
                (bits ^ old).bit_count() <= 3
                for old in self.parts.get((start, bits >> start & 65535), ())
            ):
                return "perceptual match"
        self.remember(bits)
        self.hashes.add(row["hash"])
        self.urls.add(key)
        self.originals.add(row["raw"])
        self.seen.add(name)
        return ""


def priority(row, score):
    scaled = min(1, max(row["width"], row["height"]) / 1100)
    value = score["confidence"] + min(score["margin"], 0.055) + scaled * 0.06
    if "fit" in score:
        value += score["fit"] * 0.45
    return -round(value, 6), row["id"]


def interleave(candidates):
    boxes = defaultdict(deque)
    for row, score in candidates:
        maker = (row.get("maker") or row["section"]).casefold().strip()
        boxes[(maker, score["theme"])].append((row, score))
    while boxes:
        for key in sorted(boxes, key=lambda k: priority(*boxes[k][0])):
            yield boxes[key].popleft()
            if not boxes[key]:
                del boxes[key]


def quality(row, score, style, checked_posters):
    if min(row["width"], row["height"]) < 275 or row["entropy"] < 1.5:
        return "resolution"
    if re.search(
        r"\b(?:nude[s]?|nudity|naked|nackt|erotic[a]?|pornography|lynching|negro(?:es)?|slave auction|execution of|beheading|dead bod(?:y|ies)|corpses?|rape|raping|hanged|torture|decapitation|graphic violence)\b"
        r"|\b(?:nigg(?:er|a)\w*|black[- ]?face|minstrels?y?|coons?|dark(?:y|ie|ey)s?|pick?aninny|golliwogg?s?|ku klux klan|antisemitic|nazi(?:s|sm)?|swastika|racial caricature|faggots?)\b"
        r"|\b(?:rastus|sambo|mammy|mammies|jim crow|dixie(?:land)?|confederat\w*|colou?red (?:boy|gal|girl|man|men|people|folk|mu\w+)|coolies?|chinaman|redskin\w*|squaws?|uncle tom)\b",
        " ".join(
            [
                row["title"],
                row.get("caption") or "",
                row.get("section") or "",
                *row["tags"],
            ]
        ),
        re.IGNORECASE,
    ):
        return "subject"
    if (
        score["flag"] == "hate"
        and row["hash"] in checked_posters
        and "poster" in style["tags"]
        and score["sensitive"] >= -0.023
        and score["other_safety"] >= 0.008
        and score["other_margin"] >= -0.003
    ):
        score = dict(
            score, sensitive=score["other_safety"], margin=score["other_margin"]
        )
    if score["sensitive"] < 0.008:
        return "sensitive"
    if score["margin"] < (-0.013 if score["flag"] == "specimen" else -0.003):
        return score["flag"]
    if score["confidence"] < style.get("minimum", 0.202):
        return "uncertain"
    if style.get("subjects"):
        if score.get("brief") != style["slug"]:
            raise ValueError("Rescore with --plan for " + style["slug"])
        if score["subject"] < style["subject_min"] or score["fit"] < style["fit_min"]:
            return "off brief"
    if style.get("themes") and not {score["theme"], score["other"]}.intersection(
        style["themes"]
    ):
        return "off brief"
    return ""


def arrange(plan, pools, old, ceiling):
    publishers = {p["handle"]: p for p in old.get("publishers", [])}
    sizes = Counter()
    weights = Counter()
    for handle, publisher in publishers.items():
        for board in publisher["boards"]:
            sizes[handle] += len(board["items"])
            weights[handle] += sum(thumbnail(k) for k in board["items"])
    added = 0
    queues = {}
    for style in plan["boards"]:
        key = style["slug"]
        queue = deque(interleave(pools[key]))
        existing = sum(
            len(b["items"])
            for pub in publishers.values()
            for b in pub["boards"]
            if re.fullmatch(re.escape(key) + r"(?:-\d+)?", b["slug"])
        )
        cap = max(0, style.get("max", len(queue) + existing) - existing)
        if queue and cap:
            queues[key] = (style, queue, cap)
    selected = defaultdict(list)
    while queues and added < ceiling:
        for key in list(queues):
            style, queue, cap = queues[key]
            if cap and queue:
                selected[key].append(queue.popleft()[0])
                added += 1
                if added == ceiling:
                    break
            if not queue or len(selected[key]) >= cap:
                del queues[key]
    for style in plan["boards"]:
        key = style["slug"]
        queue = deque(selected[key])
        if not queue:
            continue
        label = style["publisher"]
        name = plan["publishers"][label]
        base = "pour-" + label
        prefix = style["title"]
        shelf = 1
        latest = 0
        for handle, pub in publishers.items():
            part = re.fullmatch(re.escape(base) + r"(?:-(\d+))?", handle)
            if not part:
                continue
            for b in pub["boards"]:
                entry = re.fullmatch(re.escape(key) + r"(?:-(\d+))?", b["slug"])
                if entry and int(entry[1] or 1) > latest:
                    latest = int(entry[1] or 1)
                    shelf = int(part[1] or 1)
        volume = max(1, latest)
        while queue:
            handle = base if shelf == 1 else base + "-" + str(shelf)
            if handle not in publishers:
                suffix = "" if shelf == 1 else " " + str(shelf)
                publishers[handle] = {
                    "handle": handle,
                    "name": "Pour · " + name + suffix,
                    "bio": "A public reference collection curated by WLKR.SI for Pour. Each image links to its source.",
                    "boards": [],
                }
            pub = publishers[handle]
            room = 2050 - sizes[handle]
            if room < min(50, len(queue)) or weights[handle] > 224_000_000:
                if volume == latest:
                    volume += 1
                shelf += 1
                continue
            slug = key if volume == 1 else key + "-" + str(volume)
            board = next((b for b in pub["boards"] if b["slug"] == slug), None)
            limit = min(460, style.get("size", 320))
            if board and len(board["items"]) >= limit:
                volume += 1
                continue
            if not board:
                slots = min(room, len(queue))
                parts = (slots + limit - 1) // limit
                limit = (slots + parts - 1) // parts
                board = {
                    "slug": slug,
                    "title": prefix if volume == 1 else f"{prefix} · {volume:02}",
                    "description": style["description"],
                    "tags": style["tags"],
                    "items": [],
                }
                pub["boards"].append(board)
            count = min(room, limit - len(board["items"]), len(queue))
            while count > 0 and weights[handle] <= 236_000_000:
                row = queue.popleft()
                board["items"].append(row["id"])
                sizes[handle] += 1
                weights[handle] += thumbnail(row["id"])
                count -= 1
            volume += 1
    return list(publishers.values()), added


def thumbnail(key):
    return Path("thumbs", key + ".png").stat().st_size


def main():
    parser = argparse.ArgumentParser(
        description="Propose an edition from curator-approved sources and visual groups"
    )
    for flag in ("plan", "scores", "matches", "baseline", "moderation", "out"):
        parser.add_argument("--" + flag, type=Path, required=True)
    parser.add_argument("--previous", type=Path)
    parser.add_argument("--limit", type=int, default=300)
    parser.add_argument("--allow", type=Path)
    args = parser.parse_args()
    if args.limit < 1 or args.out.exists():
        parser.error("Use a positive batch size and a new output path")
    plan = json.loads(args.plan.read_bytes())
    checked_posters = set(plan.get("checked_posters", []))
    styles = {}
    for style in plan["boards"]:
        for group in style["from"]:
            if group in styles:
                raise ValueError("Ambiguous board " + group)
            styles[group] = style
    scores = {row["id"]: row for row in records(args.scores)}
    prior = json.loads(args.baseline.read_bytes())
    old = json.loads(args.previous.read_bytes()) if args.previous else {}
    if args.allow:
        eligible = set(json.loads(args.allow.read_bytes()))
    else:
        eligible = set(scores)
    pinned = {
        name
        for pub in old.get("publishers", [])
        for b in pub["boards"]
        for name in b["items"]
    }
    checks = json.loads(args.matches.with_suffix(".proof.json").read_bytes())
    if checks["baseline"] != prior.get("baseline", []) or any(
        hashlib.sha256(path.read_bytes()).hexdigest() != checks[key]
        for key, path in (("pairs", args.matches), ("scores", args.scores))
    ):
        raise ValueError(
            "Repeat visual matching against this exact candidate pool and baseline"
        )
    if not eligible.issubset(scores):
        raise ValueError("Review the entire shortlist before selection")
    if not pinned.issubset(scores):
        raise ValueError("Missing scores for previously approved content")
    approved = eligible | pinned
    matches = neighbors(args.matches, set(scores) | set(prior.get("baseline", [])))
    screen = Screening(plan, prior, matches, json.loads(args.moderation.read_bytes()))
    rejected = Counter()
    log = args.out.with_suffix(".decisions.jsonl")
    pool = []
    with log.open("x", encoding="utf-8") as decisions:

        def reject(name, reason):
            rejected[reason] += 1
            decisions.write(json.dumps({"id": name, "reason": reason}) + "\n")

        for key in sorted(approved):
            if not re.fullmatch("[a-f0-9]{24}", key):
                raise ValueError("Invalid identifier")
            row = json.loads(Path("receipts", key + ".json").read_bytes())
            if (
                row["id"] != key
                or hashlib.sha256(row["url"].encode()).hexdigest()[:24] != key
            ):
                raise ValueError("Invalid receipt " + key)
            style = styles.get(row["board"])
            if not style:
                reject(key, "unassigned")
            elif not reviewed(row, plan["sources"]):
                reject(key, "rights")
            elif not Path("analysis", key + ".json").is_file():
                reject(key, "unprepared")
            elif key in pinned:
                reason = screen.duplicate(row)
                if reason:
                    raise ValueError(
                        f"Retire or recheck {key} before proposing a new edition ({reason})"
                    )
            elif reason := quality(row, scores[key], style, checked_posters):
                reject(key, reason)
            else:
                pool.append((row, scores[key]))
        if not pinned.issubset(screen.seen - screen.excluded):
            raise ValueError("Previously approved content has unreviewed metadata")
        grouped = defaultdict(list)
        for row, score in sorted(pool, key=lambda pair: priority(*pair)):
            reason = screen.duplicate(row)
            if reason:
                reject(row["id"], reason)
            else:
                grouped[styles[row["board"]]["slug"]].append((row, score))
    publishers, added = arrange(plan, grouped, old, args.limit)
    if len(publishers) > 48 or any(len(p["boards"]) > 100 for p in publishers):
        raise ValueError("Consolidate the studio publishers before staging")
    published_at = time.time_ns() // 1_000_000
    first_published = {}
    for pub in publishers:
        offset = 0
        for board in pub["boards"]:
            for key in board["items"]:
                if key in pinned:
                    stamp = old.get("first_published", {}).get(
                        key, old["published_at"] - offset
                    )
                else:
                    stamp = published_at
                first_published[key] = stamp
                offset += 1
    manifest = {
        "version": 1,
        "published_at": published_at,
        "first_published": first_published,
        "neighbors": True,
        **{
            k: prior.get(k, [])
            for k in ("baseline", "baseline_sources", "baseline_raw")
        },
        "publishers": publishers,
    }
    with args.out.open("x", encoding="utf-8") as out:
        json.dump(manifest, out, ensure_ascii=False, separators=(",", ":"))
    print(
        json.dumps(
            {
                "added": added,
                "pinned": len(pinned),
                "publishers": len(publishers),
                "boards": sum(len(p["boards"]) for p in publishers),
                "held": dict(rejected),
                "proposal": str(args.out),
            }
        )
    )


if __name__ == "__main__":
    main()
