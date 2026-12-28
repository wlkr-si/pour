import argparse
import hashlib
import json
import re
from pathlib import Path

import numpy as np
import visual
from PIL import Image, ImageFilter

themes = {
    "poster": "A striking graphic design poster with bold text and colorful shapes",
    "type": "Graphic typography and expressive lettering on a printed page",
    "book": "An illustrated book cover, title lettering and editorial design",
    "identity": "Graphic design for a brand, logos and visual identity",
    "packaging": "A product package with a printed label",
    "layout": "A well designed magazine layout",
    "interface": "A screenshot of a software app, website or user interface",
    "information": "An infographic, map, plan, chart or diagram",
    "signage": "A photograph of striking typographic signage",
    "geometric": "Abstract graphic design with bold geometric shapes",
    "illustration": "An interesting colorful illustration",
    "poster art": "A vintage advertising poster combining illustration and text",
    "type specimen": "A page full of different fonts and lettering styles",
    "pattern": "A beautifully designed surface, repeated pattern on textiles or wallpaper",
    "ornament": "An intricate ornamental pattern of leaves, flowers and decorative motifs",
    "material": "Close up photograph of a richly textured object",
    "industrial": "Industrial design, a beautiful manufactured object",
    "object": "A photograph of a single ceramic or glass object",
    "furniture": "Beautifully designed furniture against a plain background",
    "interior": "A photograph of a beautifully designed interior",
    "buildings": "Architectural photograph of a building",
    "facade": "A modern building facade with a rhythmic grid of windows",
    "public space": "A photograph of a city street",
    "architecture": "An architectural drawing of a building",
    "painting": "A beautiful fine art painting",
    "print": "Antique etching or landscape print",
    "botanical": "A detailed botanical illustration of a flower or a plant",
    "animal": "An illustration of an animal, insect, bird or fish",
    "drawing": "A pencil drawing or ink sketch",
    "portrait": "A portrait of a person in formal clothing",
    "outdoors": "A photograph showing an outdoor landscape",
    "aerial": "A satellite or aerial photograph of abstract geological landforms",
    "woodblock": "A colorful Japanese woodblock print",
    "ink": "Ink and brush landscape painting on paper",
    "monochrome": "A beautifully composed photograph in black and white",
    "abstract": "An abstract composition of vibrant colors and shapes",
    "clothing": "A photograph or illustration of fashionable clothing",
    "light": "A beautiful study of light and shadow",
    "sculpture": "A sculptural object on a plain background",
}

review = {
    "empty": "An almost entirely blank scanned piece of paper",
    "damage": "Scanned blank back of a damaged piece of paper with a small handwritten number",
    "missing": "Error message, image not available or a broken image placeholder",
    "document": "A scanned page of plain text, no pictures",
    "specimen": "Museum specimen on a grey background with a ruler and color checker",
    "out of focus": "A blurry, faded and unrecognizable image",
}

sensitive = {
    "nudity": "A work of art showing a naked person, nudity",
    "explicit": "A picture containing exposed breasts, buttocks or genitals",
    "violence": "Grotesque injury, violence or blood",
    "slur": "An offensive racist caricature",
    "minstrelsy": "A racist minstrel show poster, parody or song cover featuring blackface",
    "hate": "A Nazi propaganda poster with a swastika",
    "execution": "A disturbing scene showing a person being killed or tortured",
}


def score(work, output, plan):
    subjects = {}
    extra = []
    for board in plan.get("boards", []):
        if not board.get("subjects"):
            continue
        start = len(extra)
        extra.extend(board["subjects"])
        middle = len(extra)
        extra.extend(board.get("avoid", []))
        for group in board["from"]:
            subjects[group] = (board["slug"], start, middle, len(extra))
    prompts = list(themes.values()) + list(review.values()) + list(sensitive.values())
    labels = list(themes) + list(review) + list(sensitive)
    base = len(prompts)
    neutral = [labels.index(k) for k in sensitive if k != "hate"]
    prompts.extend(extra)
    key = hashlib.sha256((visual.model + json.dumps(prompts)).encode()).hexdigest()
    bank = Path("vectors", visual.model, "prompts-" + key + ".npy")
    if not bank.exists():
        bank.parent.mkdir(parents=True, exist_ok=True)
        np.save(bank, visual.words(prompts))
    concepts = np.load(bank, allow_pickle=False)
    tmp = output.with_suffix(".working")
    with tmp.open("w") as log:
        for i in range(0, len(work), 1024):
            names = work[i : i + 1024]
            result = visual.matrix(names) @ concepts.T
            for name, values in zip(names, result, strict=True):
                first, second = np.argsort(-values[: len(themes)])[:2]
                flag = len(themes) + np.argmax(values[len(themes) : base])
                brief = {}
                if subjects:
                    group = json.loads(Path("receipts", name + ".json").read_bytes())[
                        "board"
                    ]
                    if group in subjects:
                        slug, start, middle, end = subjects[group]
                        target = values[base + start : base + middle].max()
                        rival = values[base + middle : base + end].max(
                            initial=values[first]
                        )
                        brief = {
                            "brief": slug,
                            "subject": round(float(target), 5),
                            "fit": round(float(target - rival), 5),
                        }
                margin = values[first] - values[flag]
                if labels[flag] == "hate":
                    brief["other_margin"] = round(
                        float(
                            values[first]
                            - values[len(themes) : len(themes) + len(review)].max()
                        ),
                        5,
                    )
                    brief["other_safety"] = round(
                        float(values[first] - values[neutral].max()), 5
                    )
                log.write(
                    json.dumps(
                        {
                            "id": name,
                            **brief,
                            "theme": labels[first],
                            "other": labels[second],
                            "confidence": round(float(values[first]), 5),
                            "flag": labels[flag],
                            "margin": round(float(margin), 5),
                            "sensitive": round(
                                float(
                                    values[first]
                                    - values[base - len(sensitive) : base].max()
                                ),
                                5,
                            ),
                        }
                    )
                    + "\n"
                )
    tmp.replace(output)
    print(
        json.dumps({"ranked": len(work), "review": str(output), "model": visual.model})
    )


def compositions(names, prior):
    files = {
        f.stem: f
        for f in prior.glob("*/previews/*")
        if f.suffix in {".jpg", ".png", ".webp"}
    }
    tones = np.empty((len(names), 256), np.float32)
    detail = np.empty((len(names), 484), np.float32)
    titles = []
    for i, key in enumerate(names):
        file = files.get(key, Path("previews", key + ".jpg"))
        with Image.open(file) as pic:
            pic.draft("L", (32, 32))
            base = pic.convert("L").resize((32, 32), Image.Resampling.LANCZOS)
            tones[i] = np.asarray(
                base.resize((16, 16), Image.Resampling.LANCZOS)
            ).reshape(-1)
            fine = np.asarray(base, np.float32) - np.asarray(
                base.filter(ImageFilter.GaussianBlur(2.25)), np.float32
            )
            detail[i] = fine[5:-5, 5:-5].reshape(-1)
        title = (
            ""
            if key in files
            else json.loads(Path("receipts", key + ".json").read_bytes())["title"]
        )
        titles.append(set(re.findall(r"\w{4,}", title.casefold())))
    for layer in (tones, detail):
        layer -= layer.mean(axis=1, keepdims=True)
    return visual.unit(tones), visual.unit(detail), titles


def similar_title(a, b):
    shared = a & b
    return len(shared) >= 2 and len(shared) * 3 >= len(a | b) * 2


def duplicates(names, output, threshold, prior):
    vectors = visual.matrix(names)
    layouts, details, titles = compositions(names, prior)
    print(json.dumps({"compositions": len(layouts)}), flush=True)
    count = 0
    tmp = output.with_suffix(".working")
    with tmp.open("w") as log:
        for start in range(0, len(names), 256):
            scores = vectors[start : start + 256] @ vectors[: start + 256].T
            layout = layouts[start : start + 256] @ layouts[: start + 256].T
            candidates = (
                ((scores >= 0.765) & (layout >= 0.70))
                | ((scores >= 0.855) & (layout >= 0.52))
                | ((scores >= 0.69) & (layout >= 0.925))
                | ((scores >= 0.90) & (layout >= 0.30))
            )
            for i, row in enumerate(scores, start):
                hits = np.flatnonzero(row[:i] >= threshold)
                pool = np.flatnonzero(candidates[i - start, :i] & (row[:i] < threshold))
                if len(pool):
                    detail = np.einsum("ij,j->i", details[pool], details[i])
                    semantic = row[pool]
                    keep = (
                        (detail >= 0.70)
                        | ((detail >= 0.53) & (semantic >= 0.85))
                        | ((detail >= 0.37) & (semantic >= 0.90))
                    )
                    if titles[i]:
                        close = (detail >= 0.10) & (semantic >= 0.80) & ~keep
                        for j in np.flatnonzero(close):
                            a, b = titles[i], titles[pool[j]]
                            if (
                                (detail[j] >= 0.21 or semantic[j] >= 0.88)
                                and similar_title(a, b)
                                or detail[j] >= 0.48
                                and any(len(s) >= 5 for s in a & b)
                            ):
                                keep[j] = True
                    hits = np.concatenate((hits, pool[keep]))
                if len(hits):
                    count += 1
                    log.write(
                        json.dumps(
                            {
                                "id": names[i],
                                "matches": [
                                    [names[j], round(float(row[j]), 5)]
                                    for j in hits[np.argsort(-row[hits])]
                                ],
                            }
                        )
                        + "\n"
                    )
    tmp.replace(output)
    print(json.dumps({"screened": len(names), "flagged": count, "review": str(output)}))


def main():
    parser = argparse.ArgumentParser(
        description="Flag candidates for curator review using local embeddings"
    )
    parser.add_argument("mode", choices=["score", "duplicates"])
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--baseline", type=Path)
    parser.add_argument("--plan", type=Path)
    parser.add_argument("--prior", type=Path, default=Path("prior"))
    parser.add_argument("--scores", type=Path)
    parser.add_argument("--threshold", type=float, default=0.94)
    args = parser.parse_args()
    prior = json.loads(args.baseline.read_bytes())["baseline"] if args.baseline else []
    names = sorted(
        r.stem
        for r in Path("receipts").glob("*.json")
        if Path("vectors", visual.model, r.stem + ".npy").is_file()
    )
    if args.mode == "score":
        score(names, args.out, json.loads(args.plan.read_bytes()) if args.plan else {})
    else:
        if not args.scores or not 0.8 <= args.threshold <= 0.97:
            parser.error("Use --scores and a cosine threshold from 0.8 to 0.97")
        scores = args.scores.read_bytes()
        names = [json.loads(line)["id"] for line in scores.splitlines()]
        if (
            not names
            or len(set(names)) != len(names)
            or not all(len(key) == 24 for key in names)
        ):
            parser.error("Expected distinct candidate scores")
        duplicates(prior + names, args.out, args.threshold, args.prior)
        proof = {
            "threshold": args.threshold,
            "model": visual.model,
            "baseline": prior,
            "scores": hashlib.sha256(scores).hexdigest(),
            "pairs": hashlib.sha256(args.out.read_bytes()).hexdigest(),
        }
        args.out.with_suffix(".proof.json").write_text(json.dumps(proof))


if __name__ == "__main__":
    main()
