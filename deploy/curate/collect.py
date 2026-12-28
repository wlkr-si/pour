import argparse
import asyncio
import collections
import hashlib
import io
import json
import os
import pathlib
import random
import re
import shutil
import subprocess
import tempfile
import time
from urllib.parse import urljoin, urlsplit

import aiohttp
from PIL import Image, ImageOps, ImageStat

Image.MAX_IMAGE_PIXELS = 55_000_000
p = pathlib.Path
allow = set()
max_bytes = 22_000_000


def digest(data):
    return hashlib.sha256(data).hexdigest()


def savefile(file, data):
    tmp = p(file + "." + str(os.getpid()) + ".incomplete")
    tmp.write_bytes(data)
    tmp.replace(file)


def raster(row, data):
    kind = row.get("format", "").lower()
    if kind not in {"pdf", "svg", "jxl"}:
        return data
    page = str(int(row.get("page", 1)))
    if not 1 <= int(page) <= 2048:
        raise ValueError("page")
    tools = {
        "pdf": [
            "pdftoppm",
            "-singlefile",
            "-png",
            "-scale-to",
            "1500",
            "-f",
            page,
            "/source",
            "/work/review",
        ],
        "svg": [
            "rsvg-convert",
            "-a",
            "-w",
            "1500",
            "-h",
            "1500",
            "-o",
            "/work/review.png",
            "/source",
        ],
        "jxl": ["djxl", "/source", "/work/review.png", "--num_threads=1"],
    }
    with tempfile.TemporaryDirectory() as tmp:
        source = p(tmp, "input")
        source.write_bytes(data)
        output = p(tmp, "work")
        output.mkdir()
        args = [
            "prlimit",
            "--as=1073741824",
            "--fsize=80000000",
            "--cpu=15",
            "--",
            "bwrap",
            "--unshare-all",
            "--die-with-parent",
            "--new-session",
            "--ro-bind",
            "/usr",
            "/usr",
            "--symlink",
            "usr/lib",
            "/lib",
            "--symlink",
            "usr/lib64",
            "/lib64",
            "--dev",
            "/dev",
            "--proc",
            "/proc",
            "--ro-bind-try",
            "/etc/fonts",
            "/etc/fonts",
            "--tmpfs",
            "/tmp",
            "--ro-bind",
            str(source),
            "/source",
            "--bind",
            str(output),
            "/work",
            "--chdir",
            "/work",
            "--clearenv",
            "--setenv",
            "PATH",
            "/usr/bin",
            "--setenv",
            "HOME",
            "/tmp",
            *tools[kind],
        ]
        subprocess.run(
            args,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            check=True,
            timeout=22,
        )
        result = output / "review.png"
        if (
            result.is_symlink()
            or not result.is_file()
            or result.stat().st_size > 80_000_000
        ):
            raise ValueError("render")
        action = {
            "pdf": "Page " + page + " rendered",
            "svg": "Vector rendered",
            "jxl": "Image resized",
        }[kind]
        row["changes"] = action + " and converted to WebP by Pour."
        return result.read_bytes()


def derive(o, data):
    original = digest(data)
    if (
        o.get("source_sha1")
        and hashlib.sha1(data, usedforsecurity=False).hexdigest() != o["source_sha1"]
    ):
        raise ValueError("source changed")
    data = raster(o, data)
    if len(data) < 1200 or len(data) < 4096 and "format" not in o:
        raise ValueError("tiny")
    name = o["id"]
    with Image.open(io.BytesIO(data)) as im:
        if im.format not in ("JPEG", "TIFF", "WEBP", "PNG", "GIF", "AVIF", "JPEG2000"):
            raise ValueError("format")
        w, h = im.size
        if (
            min(w, h) < 285
            or max(w, h) < 620
            or (max(w, h) / min(w, h) > 3.3)
            or w * h > 56_000_000
        ):
            raise ValueError("size")
        if im.format == "JPEG" and min(w, h) > 2600:
            im.draft("RGB", (1460, 1460))
        im = ImageOps.exif_transpose(im)
        if im.mode in ("RGBA", "LA", "P") or "transparency" in im.info:
            tmp = im.convert("RGBA")
            im = Image.new("RGB", im.size, "#ffffff")
            im.paste(tmp, mask=tmp.getchannel("A"))
        im = im.convert("RGB")
        im.thumbnail((1280, 1280), Image.Resampling.LANCZOS)
        probe = im.resize((48, 48), Image.Resampling.LANCZOS)
        grey = probe.convert("L")
        if max(ImageStat.Stat(probe).stddev) < 8 or grey.entropy() < 1.05:
            raise ValueError("flat")
        palette = probe.quantize(6, method=Image.Quantize.MEDIANCUT)
        vals = palette.getpalette()
        colors = [
            "#{:02x}{:02x}{:02x}".format(*tuple(vals[i * 3 : i * 3 + 3]))
            for count, i in sorted(palette.getcolors(), reverse=True)
            if count > 44
        ]
        small = grey.resize((9, 8), Image.Resampling.LANCZOS)
        dh = sum(
            (small.getpixel((x, y)) > small.getpixel((x + 1, y))) << (8 * y + x)
            for y in range(8)
            for x in range(8)
        )
        out = io.BytesIO()
        im.save(out, "WEBP", method=3, quality=88)
        blob = out.getvalue()
        rec = {
            **o,
            "hash": digest(blob),
            "raw": original,
            "width": im.width,
            "height": im.height,
            "bytes": len(blob),
            "dhash": f"{dh:016x}",
            "colors": colors,
            "entropy": round(grey.entropy(), 3),
        }
        savefile("output/" + name + ".webp", blob)
        savefile(
            "receipts/" + name + ".json", json.dumps(rec, ensure_ascii=False).encode()
        )
        return "accepted"


class Gateway:
    def __init__(self, speed, retry):
        self.speed = speed
        self.retry = retry
        self.locks = collections.defaultdict(asyncio.Lock)
        self.next = {}
        self.halt = set()
        self.block = collections.Counter()

    async def get(self, session, url, depth=0):
        q = urlsplit(url)
        host = q.hostname
        if (
            q.scheme != "https"
            or q.username
            or q.password
            or host not in allow
            or q.port
            or q.fragment
        ):
            raise ValueError("hostname")
        async with self.locks[host]:
            if host in self.halt:
                raise ValueError("stopped")
            await asyncio.sleep(max(self.next.get(host, 0) - time.monotonic(), 0))
            self.next[host] = time.monotonic() + self.speed + random.uniform(0, 0.12)
        async with session.get(url, allow_redirects=False) as res:
            if res.status in (301, 302, 307, 308) and depth < 2:
                return await self.get(
                    session, urljoin(url, res.headers["Location"]), depth + 1
                )
            if res.status in (403, 429, 503):
                self.block[host] += 1
                after = res.headers.get("Retry-After", "45")
                self.next[host] = time.monotonic() + max(
                    30, int(after) if after.isnumeric() else 45
                )
                if self.block[host] >= 4 or res.status in (429, 503):
                    self.halt.add(host)
            if res.status != 200:
                raise ValueError(str(res.status))
            self.block[host] = 0
            if (res.content_length or 0) > max_bytes:
                raise ValueError("oversize")
            data = bytearray()
            async for chunk in res.content.iter_chunked(65536):
                data.extend(chunk)
                if len(data) > max_bytes:
                    raise ValueError("oversize")
            return bytes(data)


async def ingest(session, gateway, o):
    name = o["id"]
    target = "receipts/" + name + ".json"
    if p(target).exists() and p("output/" + name + ".webp").exists():
        return "existing"
    if p("invalid/" + name + ".json").exists() and not gateway.retry:
        return "skipped"
    try:
        data = await gateway.get(session, o["src"])
        status = await asyncio.to_thread(derive, o, data)
        p("invalid/" + name + ".json").unlink(missing_ok=True)
        return status
    except (
        aiohttp.ClientError,
        OSError,
        EOFError,
        ValueError,
        subprocess.SubprocessError,
        Image.DecompressionBombError,
    ) as e:
        err = str(e)[:100] if type(e) is ValueError else type(e).__name__
        if err != "stopped":
            savefile(
                "invalid/" + name + ".json",
                json.dumps({"src": o["src"], "error": err}).encode(),
            )
        return err


async def main(args):
    for folder in ("output", "receipts", "invalid"):
        p(folder).mkdir(exist_ok=True)
    allow.update(args.host)
    t = time.monotonic()
    g = Gateway(args.delay, args.retry)
    tasks = []
    seen = set()
    ct = collections.Counter()
    idx = 0
    for source in args.inputs:
        for line in source.open():
            o = json.loads(line)
            o["id"] = digest(o["url"].encode())[:24]
            if o["id"] in seen:
                continue
            seen.add(o["id"])
            if not all(
                isinstance(o.get(k), str) and o[k].strip()
                for k in [
                    "url",
                    "src",
                    "board",
                    "title",
                    "license",
                    "license_url",
                    "source",
                    "evidence",
                ]
            ):
                raise ValueError("Missing source metadata for " + o["id"])
            if (
                not all(
                    o[k].startswith("https://") for k in ("url", "src", "license_url")
                )
                or urlsplit(o["src"]).hostname not in allow
            ):
                raise ValueError("Unreviewed image host on " + o["id"])
            if not re.fullmatch(
                r"Public domain|CC0(?: 1\.0)?|CC BY(?:-SA)? (?:[1-4]\.0|2\.5)(?: [A-Z]{2,3})?",
                o["license"],
            ):
                raise ValueError("Unreviewed license on " + o["id"])
            if (not args.retry and p("invalid/" + o["id"] + ".json").is_file()) or (
                p("receipts/" + o["id"] + ".json").is_file()
                and p("output/" + o["id"] + ".webp").is_file()
            ):
                ct["known"] += 1
                continue
            tasks.append(o)
    tasks = tasks[: args.limit]

    async def worker(session):
        nonlocal idx
        while idx < len(tasks):
            row = tasks[idx]
            idx += 1
            if idx % 50 == 1:
                disk = shutil.disk_usage(".")
                if disk.free / disk.total < 0.08:
                    raise ValueError("low disk")
            status = await ingest(session, g, row)
            ct[status] += 1

            if g.halt:
                return

    async with aiohttp.ClientSession(
        timeout=aiohttp.ClientTimeout(total=44),
        headers={
            "User-Agent": "Pour/1.0 (https://pour.sh; design archive; open access)"
        },
    ) as session:
        await asyncio.gather(*(worker(session) for _ in range(args.jobs)))
    print(
        json.dumps(
            {
                "input": len(seen),
                "attempted": idx,
                "counts": ct,
                "halted": sorted(g.halt),
                "seconds": round(time.monotonic() - t),
            }
        )
    )
    if g.halt:
        raise SystemExit(2)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(
        description="Prepare a paced batch of reviewed public images for visual selection"
    )
    parser.add_argument("inputs", nargs="+", type=p)
    parser.add_argument("--host", action="append", required=True)
    parser.add_argument("--jobs", type=int, choices=range(1, 5), default=2)
    parser.add_argument("--limit", type=int, default=300)
    parser.add_argument("--delay", type=float, default=2)
    parser.add_argument("--retry", action="store_true")
    args = parser.parse_args()
    if not (1 <= args.limit <= 100000 and 1 <= args.delay <= 120):
        parser.error("Use a positive limit and a delay of 1 to 120 seconds")
    asyncio.run(main(args))
