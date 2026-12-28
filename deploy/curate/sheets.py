import argparse
import json
import random
import re
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont


def read(path):
    return [json.loads(line) for line in path.read_bytes().splitlines() if line.strip()]


def candidates(args):
    previous = set()
    if args.previous:
        edition = json.loads(args.previous.read_bytes())
        previous.update(edition.get("baseline", []))
        for publisher in edition["publishers"]:
            for board in publisher["boards"]:
                previous.update(board["items"])
    if args.selection:
        for publisher in json.loads(args.selection.read_bytes())["publishers"]:
            for board in publisher["boards"]:
                if re.search(args.board, board["slug"]):
                    for key in board["items"]:
                        if key not in previous:
                            yield [(key, board["slug"])]
        return
    if args.matches:
        for pair in read(args.matches):
            for key, similarity in pair["matches"]:
                if pair["id"] in previous and key in previous:
                    continue
                if args.low <= similarity <= args.high:
                    yield [(pair["id"], f"{similarity:.3f}"), (key, "match")]
                    break
        return
    for row in read(args.scores) if args.scores else []:
        if row["id"] in previous:
            continue
        value = row[args.field]
        if not (args.low <= value <= args.high and re.search(args.flag, row["flag"])):
            continue
        if not re.search(args.theme, row["theme"]):
            continue
        key = row["id"]
        receipt = json.loads(Path("receipts", key + ".json").read_bytes())
        if re.search(args.board, receipt["board"]):
            yield [(key, f"{row['theme']} {value:.2f}")]


def main():
    parser = argparse.ArgumentParser(description="Review a local sample with image IDs")
    sources = parser.add_mutually_exclusive_group(required=True)
    for name in ["selection", "matches", "scores"]:
        sources.add_argument("--" + name, type=Path)
    parser.add_argument("--previous", type=Path)
    parser.add_argument("--board", default="")
    parser.add_argument("--theme", default="")
    parser.add_argument("--flag", default="")
    parser.add_argument(
        "--field", choices=["sensitive", "margin", "confidence"], default="margin"
    )
    parser.add_argument("--low", type=float, default=-1.0)
    parser.add_argument("--high", type=float, default=1.0)
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--seed", default="print-room")
    parser.add_argument("--page", type=int, default=1)
    parser.add_argument("--columns", type=int, default=8)
    parser.add_argument("--rows", type=int, default=6)
    parser.add_argument("--size", type=int, default=150)
    args = parser.parse_args()
    width, height = args.size, args.size + 20
    groups = list(candidates(args))
    random.Random(args.seed).shuffle(groups)
    columns = args.columns
    if args.matches and columns % 2:
        parser.error("Use an even number of columns for pairs")
    count = columns * args.rows // (2 if args.matches else 1)
    start = count * (args.page - 1)
    if not (1 <= columns <= 20 and 1 <= args.rows <= 30 and 80 <= width <= 500):
        parser.error(f"Check dimensions or sample range ({len(groups)} groups)")
    pages = (len(groups) + count - 1) // count
    if args.page == 1 and not groups and args.previous:
        print(json.dumps({"groups": 0, "pages": 0, "shown": 0}))
        return
    if not 1 <= args.page <= pages:
        parser.error(f"Check sample range ({len(groups)} groups, {pages} pages)")
    prior = (
        {p.stem: p for p in Path("prior").glob("*/previews/*")} if args.matches else {}
    )
    sheet = Image.new("RGB", (columns * width, args.rows * height), "#f5f3ef")
    draw = ImageDraw.Draw(sheet)
    font = ImageFont.load_default(size=11)
    shown = []
    for group in groups[start : start + count]:
        for key, label in group:
            x, y = len(shown) % columns * width, len(shown) // columns * height
            with Image.open(prior.get(key, Path("output", key + ".webp"))) as picture:
                picture.thumbnail((width - 4, width - 4))
                sheet.paste(
                    picture,
                    (
                        x + (width - picture.width) // 2,
                        y + (width - picture.height) // 2,
                    ),
                )
            caption = f"{key[:6]}  {label}"
            if draw.textlength(caption, font=font) > width - 6:
                while draw.textlength(caption + "…", font=font) > width - 6:
                    caption = caption[:-1]
                caption += "…"
            draw.text((x + 3, y + width), caption, fill="#262320", font=font)
            shown.append(key)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(args.out, quality=90)
    args.out.with_suffix(".json").write_text(json.dumps(shown))
    result = {
        "groups": len(groups),
        "pages": pages,
        "shown": len(shown),
        "file": str(args.out),
    }
    print(json.dumps(result))


if __name__ == "__main__":
    main()
