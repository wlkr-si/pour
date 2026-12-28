import argparse
import json
import re
from functools import lru_cache
from pathlib import Path

import cv2
import numpy as np
import visual

cv2.setNumThreads(1)
detector = cv2.ORB_create(nfeatures=450, edgeThreshold=17, fastThreshold=10)
matcher = cv2.BFMatcher(cv2.NORM_HAMMING)


def keys(file):
    edition = json.loads(file.read_bytes())
    return [
        key
        for pub in edition["publishers"]
        for board in pub["boards"]
        for key in board["items"]
    ]


@lru_cache(maxsize=512)
def pixels(path):
    image = cv2.imread(str(path), cv2.IMREAD_GRAYSCALE)
    if image is None:
        raise ValueError("Missing preview " + path.name)
    scale = 310 / max(image.shape)
    image = cv2.resize(image, None, fx=scale, fy=scale, interpolation=cv2.INTER_AREA)
    return image


@lru_cache(maxsize=65536)
def features(path):
    pts, descriptors = detector.detectAndCompute(pixels(path), None)
    return np.float32([p.pt for p in pts]), descriptors


def compare(a, b):
    left, src = features(a)
    right, dst = features(b)
    if min(len(left), len(right)) < 8:
        return 0, 0
    pairs = [
        (m.queryIdx, m.trainIdx)
        for m, n in matcher.knnMatch(src, dst, k=2)
        if m.distance < 0.77 * n.distance and m.distance < 66
    ]
    if len(pairs) < 6:
        return 0, 0
    i, j = np.array(pairs).T
    transform, valid = cv2.estimateAffinePartial2D(
        left[i], right[j], ransacReprojThreshold=5
    )
    if transform is None or valid.sum() < 6:
        return 0, 0
    area = cv2.contourArea(cv2.convexHull(left[i][valid.ravel() > 0]))
    if area < 1000:
        return 0, 0
    first, second = pixels(a), pixels(b)
    size = second.shape[::-1]
    mask = cv2.warpAffine(np.ones_like(first), transform, size)
    keep = cv2.erode(mask, np.ones((7, 7), np.uint8)) > 0
    if not keep.any():
        return 0, 0
    warped = cv2.warpAffine(first.astype(np.float32), transform, size)
    target = second.astype(np.float32)

    def correlation(x, y):
        x, y = x[keep], y[keep]
        x, y = x - x.mean(), y - y.mean()
        return abs(
            float(x @ y) / max(0.01, float(np.linalg.norm(x) * np.linalg.norm(y)))
        )

    x, y = (cv2.GaussianBlur(img, (5, 5), 1) for img in (warped, target))
    detail = correlation(
        x - cv2.GaussianBlur(warped, (19, 19), 5),
        y - cv2.GaussianBlur(target, (19, 19), 5),
    )
    score = max(detail, 0.4 * correlation(x, y) + 0.6 * detail)
    return int(valid.sum()), round(min(score, 1.0), 4)


def main():
    parser = argparse.ArgumentParser(
        description="Find scans and crops for side-by-side review"
    )
    parser.add_argument("selection", type=Path)
    parser.add_argument("--previous", type=Path)
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    baseline = json.loads(args.selection.read_bytes()).get("baseline", [])
    approved = set(keys(args.previous)) if args.previous else set()
    current = keys(args.selection)
    if any(not re.fullmatch("[a-f0-9]{64}", k) for k in baseline) or any(
        not re.fullmatch("[a-f0-9]{24}", k) for k in current
    ):
        parser.error("Invalid selection")
    old = baseline + [k for k in current if k in approved]
    new = [k for k in current if k not in approved]
    names = old + new
    if not new or len(set(names)) != len(names) or len(names) > 120000:
        parser.error("Use a distinct selection with new work")
    prior = {p.stem: p for p in Path("prior").glob("*/previews/*")}
    paths = [prior.get(k, Path("previews", k + ".jpg")) for k in names]
    matrix = visual.matrix(names)
    checked = flagged = 0
    with args.out.open("x") as log:
        for start in range(len(old), len(names), 128):
            scores = matrix[start : start + 128] @ matrix.T
            for i, row in enumerate(scores, start):
                candidates = np.flatnonzero(row[:i] >= 0.775)
                for j in candidates[np.argsort(-row[candidates])[:32]]:
                    hits, score = compare(paths[i], paths[j])
                    checked += 1
                    if hits >= 26 or score >= 0.36:
                        entry = {
                            "id": names[i],
                            "matches": [[names[j], score]],
                            "points": hits,
                        }
                        print(json.dumps(entry), file=log)
                        flagged += 1
    print(json.dumps({"new": len(new), "compared": checked, "review": flagged}))


if __name__ == "__main__":
    main()
