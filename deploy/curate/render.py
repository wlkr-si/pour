import argparse
import concurrent.futures
import hashlib
import io
import json
import math
import os
import re
import shutil
import subprocess
import time
from pathlib import Path

from PIL import Image


def digest(data):
    return hashlib.sha256(data).hexdigest()


def put(path, data):
    tmp = path.with_suffix(f".{os.getpid()}.part")
    tmp.write_bytes(data)
    tmp.replace(path)


def swatch(sample):
    angle = math.radians(sample["h"])
    return {
        "hex": sample["hex"],
        "l": round(sample["l"], 6),
        "a": round(sample["c"] * math.cos(angle), 6),
        "b": round(sample["c"] * math.sin(angle), 6),
        "weight": sample["weight"],
    }


def render(entry, binary):
    name = entry.stem
    if not re.fullmatch("[0-9a-f]{24}", name):
        raise ValueError("Unexpected filename")
    meta = Path("analysis", name + ".json")
    row = json.loads(entry.read_bytes())
    media = Path("output", name + ".webp")
    if meta.is_file() and json.loads(meta.read_bytes())["hash"] == row["hash"]:
        return False
    if (
        digest(media.read_bytes()) != row["hash"]
        or digest(row["url"].encode())[:24] != name
    ):
        raise ValueError("Changed file or source")
    env = {"POUR_HOME": str(Path("analysis").resolve()), "PATH": os.defpath}
    out = subprocess.run(
        [binary, "sample", media, "--json"],
        capture_output=True,
        check=True,
        timeout=20,
        env=env,
    )
    features = json.loads(out.stdout)
    if (
        features["format"] != "webp"
        or features["width"] != row["width"]
        or features["height"] != row["height"]
    ):
        raise ValueError("Wrong image dimensions or format")
    with Image.open(media) as original:
        pic = original.convert("RGB")
        large = pic.copy()
        large.thumbnail((480, 680), Image.Resampling.LANCZOS)
        preview = io.BytesIO()
        large.save(preview, "JPEG", quality=84, optimize=True)
        pic.thumbnail((400, 400), Image.Resampling.LANCZOS)
        thumb = io.BytesIO()
        pic.quantize(256, Image.Quantize.MEDIANCUT).save(
            thumb, format="PNG", compress_level=5
        )
    png = thumb.getvalue()
    jpg = preview.getvalue()
    put(Path("thumbs", name + ".png"), png)
    put(Path("previews", name + ".jpg"), jpg)
    record = {
        "hash": row["hash"],
        "thumb_sha256": digest(png),
        "preview_sha256": digest(jpg),
        "thumb_bytes": len(png),
        "preview_bytes": len(jpg),
        "phash": str(features["dhash"]),
        "palette": [swatch(c) for c in features["swatches"]],
    }
    put(meta, json.dumps(record, separators=(",", ":")).encode())
    return True


def main():
    parser = argparse.ArgumentParser(
        description="Prepare public review images using Pour's own visual analysis"
    )
    parser.add_argument("--pour", default=os.getenv("POUR_BIN", "pour"))
    parser.add_argument("--jobs", type=int, choices=range(1, 5), default=1)
    parser.add_argument("--limit", type=int)
    args = parser.parse_args()
    binary = shutil.which(args.pour)
    if not binary:
        parser.error("Point --pour at the compiled CLI")
    start = time.monotonic()
    for folder in ["analysis", "thumbs", "previews", "rejected"]:
        Path(folder).mkdir(exist_ok=True)
    entries = sorted(Path("receipts").glob("*.json"))
    prepared = skipped = rejected = 0
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        for index in range(0, len(entries), 100):
            disk = shutil.disk_usage(".")
            if disk.free / disk.total < 0.08:
                raise OSError("Low disk space")
            batch = entries[index : index + 100]
            if args.limit:
                batch = batch[: max(args.limit - prepared - rejected, 0)]
            if not batch:
                break
            work = [(e, pool.submit(render, e, binary)) for e in batch]
            for entry, task in work:
                try:
                    if task.result():
                        prepared += 1
                    else:
                        skipped += 1
                    Path("rejected", entry.name).unlink(missing_ok=True)
                except (ValueError, subprocess.SubprocessError, OSError) as error:
                    rejected += 1
                    put(
                        Path("rejected", entry.name),
                        json.dumps({"reason": str(error)}).encode(),
                    )
            if index % 1000 == 0:
                print(
                    "progress",
                    index + len(batch),
                    len(entries),
                    "prepared",
                    prepared,
                    "quarantined",
                    rejected,
                    "elapsed",
                    round(time.monotonic() - start),
                    flush=True,
                )
    print(json.dumps({"prepared": prepared, "cached": skipped, "rejected": rejected}))
    return 1 if rejected else 0


if __name__ == "__main__":
    raise SystemExit(main())
