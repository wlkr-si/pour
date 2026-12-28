import argparse
import hashlib
import json
import os
import pathlib
import time
from concurrent.futures import ThreadPoolExecutor

import numpy as np
import onnxruntime as ort
from PIL import Image, ImageOps
from tokenizers import Tokenizer

p = pathlib.Path
model = "6b7c523703ae26e39be4b03774966f8571c7f523"
folder = (
    p(os.environ["HF_HOME"])
    / "hub"
    / "models--Xenova--clip-vit-base-patch32"
    / "snapshots"
    / model
)
inputs = json.load((folder / "preprocessor_config.json").open())
mean = np.array(inputs["image_mean"], dtype=np.float32)
std = np.array(inputs["image_std"], dtype=np.float32)


def session(part):
    opt = ort.SessionOptions()
    opt.intra_op_num_threads = int(os.environ.get("NUM_THREADS", "3"))
    opt.inter_op_num_threads = 1
    opt.add_session_config_entry("session.intra_op.allow_spinning", "0")
    return ort.InferenceSession(
        str(folder / "onnx" / (part + "_model_quantized.onnx")),
        opt,
        providers=["CPUExecutionProvider"],
    )


def unit(x):
    return x / np.maximum(np.linalg.norm(x, axis=1, keepdims=True), 1e-8)


def words(prompts):
    tok = Tokenizer.from_file(str(folder / "tokenizer.json")).compile()
    s = session("text")
    return unit(
        np.concatenate(
            [
                s.run(None, {"input_ids": np.array([tok.encode(t).ids], np.int64)})[0]
                for t in prompts
            ]
        )
    )


def image(file):
    with Image.open(file) as pic:
        rgb = pic.convert("RGB")
        fit = ImageOps.fit(rgb, (224, 224), Image.Resampling.BICUBIC)
        return ((np.asarray(fit, np.float32) / 255 - mean) / std).transpose(2, 0, 1)


def embed(work, limit):
    prefix = p("vectors") / model
    prefix.mkdir(exist_ok=True, parents=True)
    n = 0
    start = time.monotonic()
    s = session("vision")
    todo = [
        (file, prefix / (file.stem + ".npy"))
        for file in work
        if not (prefix / (file.stem + ".npy")).is_file()
    ][:limit]
    print(json.dumps({"queued": len(todo), "revision": model}), flush=True)
    with ThreadPoolExecutor(2) as pool:
        for i in range(0, len(todo), 12):
            batch = todo[i : i + 12]
            data = np.stack(list(pool.map(image, [b[0] for b in batch])))
            feats = unit(s.run(None, {"pixel_values": data})[0])
            assert feats.shape == (len(batch), 512) and np.isfinite(feats).all()
            for feat, (_, f) in zip(feats, batch):
                tmp = f.with_suffix(".part")
                with tmp.open("wb") as out:
                    np.save(out, feat.astype("float16"))
                tmp.replace(f)
            n += len(batch)
            if n in (12, 120) or n % 600 == 0:
                print(
                    json.dumps(
                        {
                            "embedded": n,
                            "per_second": round(n / (time.monotonic() - start), 2),
                        }
                    ),
                    flush=True,
                )
    print(
        json.dumps({"ready": n, "seconds": round(time.monotonic() - start, 2)}),
        flush=True,
    )


def matrix(names):
    prefix = p("vectors") / model
    features = np.empty((len(names), 512), dtype=np.float32)
    for i, name in enumerate(names):
        if len(name) not in (24, 64) or any(c not in "0123456789abcdef" for c in name):
            raise ValueError("Missing or invalid work ID")
        row = np.load(prefix / (name + ".npy"), allow_pickle=False)
        if (
            row.shape != (512,)
            or not np.isfinite(row).all()
            or np.linalg.norm(row) < 0.9
        ):
            raise ValueError("Invalid vector " + name)
        features[i] = row
    return unit(features)


def neighbors(selection, limit):
    manifest = json.loads(selection.read_bytes())
    names = list(manifest.get("baseline", []))
    hashes = names.copy()
    boards = [-1] * len(names)
    number = 0
    for publisher in manifest["publishers"]:
        for board in publisher["boards"]:
            for name in board["items"]:
                if len(name) != 24 or any(c not in "0123456789abcdef" for c in name):
                    raise ValueError("Invalid identifier")
                row = json.loads(p("receipts", name + ".json").read_bytes())
                if (
                    row["id"] != name
                    or hashlib.sha256(
                        p("output", name + ".webp").read_bytes()
                    ).hexdigest()
                    != row["hash"]
                ):
                    raise ValueError("Rebuild stale metadata for " + name)
                names.append(name)
                hashes.append(row["hash"])
                boards.append(number)
            number += 1
    if len(hashes) != len(set(hashes)) or len(hashes) < 2 or len(names) > 120000:
        raise ValueError("Use distinct images within the studio catalogue budget")
    for key in hashes:
        if len(key) != 64 or any(c not in "0123456789abcdef" for c in key):
            raise ValueError("Invalid image hash")
    features = matrix(names)
    width = min(len(hashes) - 1, limit)
    k = min(len(hashes) - 1, width * 2)
    start = time.monotonic()
    for offset in range(0, len(hashes), 256):
        block = features[offset : offset + 256] @ features.T
        for i, scores in enumerate(block, offset):
            scores[i] = -2
            top = np.argpartition(scores, -k)[-k:]
            top = top[np.lexsort((top, -scores[top]))]
            first, rest = [], []
            used = {}
            for j in top:
                key = boards[j]
                used[key] = used.get(key, 0) + 1
                if len(first) < 12 and key >= 0 and used[key] > 5:
                    rest.append(hashes[j])
                else:
                    first.append(hashes[j])
                if len(first) >= width:
                    break
            chosen = first[:12] + rest + first[12:]
            path = p("neighbors", hashes[i][:2], hashes[i] + ".json")
            path.parent.mkdir(parents=True, exist_ok=True)
            tmp = path.with_suffix(".part")
            tmp.write_text(json.dumps(chosen[:width], separators=(",", ":")))
            tmp.replace(path)
        if offset % 4096 == 0:
            print(json.dumps({"matched": min(offset + 256, len(hashes))}), flush=True)
    print(
        json.dumps(
            {
                "images": len(names),
                "neighbors": width,
                "revision": model,
                "seconds": round(time.monotonic() - start, 2),
            }
        )
    )


def main():
    parser = argparse.ArgumentParser(
        description="Index reviewed images on this machine without sending images or taste to a model service"
    )
    commands = parser.add_subparsers(dest="command", required=True)
    make = commands.add_parser("embed")
    make.add_argument("--prior", type=p)
    make.add_argument("--limit", type=int, default=100000)
    relate = commands.add_parser("related")
    relate.add_argument("selection", type=p)
    relate.add_argument(
        "--limit", type=int, default=128, choices=range(1, 257), metavar="1..256"
    )
    args = parser.parse_args()
    if args.command == "embed":
        work = sorted(p("output").glob("*.webp"))
        if args.prior:
            work += sorted(
                file
                for file in args.prior.glob("*/previews/*")
                if file.suffix in {".jpg", ".png", ".webp"}
            )
        embed(work, args.limit)
    elif args.command == "related":
        neighbors(args.selection, args.limit)


if __name__ == "__main__":
    main()
