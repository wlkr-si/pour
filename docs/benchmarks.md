# Pour benchmarks

On Apple M1 Max, 64 GB RAM, macOS, Pour imported 500 generated PNGs in **4.353 seconds**. Fuzzy search took **6.627 ms median** with CLI startup and JSON output. The Blood CLI rendered a 2400 × 3960 poster from 50 saves in **369.882 ms**.

## Reproduce the run

From the repository root, use Bash, Python 3 with SQLite and zlib, and the project's Blood toolchain. Build once, then measure.

```sh
POUR_JOBS=4 ./tools/check --core
./tools/bench
```

Set `POUR_BIN` to measure another CLI executable. [`tools/bench`](../tools/bench) copies the CLI and web assets into a private `/tmp/pour-bench.*` directory. It checks the copy against its source before execution, uses disposable libraries and removes the directory on exit. The run needs no network or existing library.

## Local results from tools/bench

Measured 2026-12-26 with a development build reporting Pour 0.1.0. These are observations from one run on a shared workstation. Build revisions, system load and filesystem caches affect the results.

| Operation | Workload | Result |
| --- | --- | ---: |
| `build/pour` | CLI executable | 11,486,481 bytes |
| `app/target/release/Pour` | Release Rune executable on disk | 34,854,704 bytes |
| `pour --version` | 15 fresh processes | 3.604 ms median |
| `pour status --json` | 15 fresh processes, initialized empty library | 3.463 ms median |
| `pour import images --from folder --board gallery` | 500 unique 480 × 360 RGB PNGs | 4.353 s · 114.87 images/s |
| `pour search --color '#dc1f3a'` | 393 results | 7.871 ms median |
| `pour search --mood warm` | 49 results | 6.729 ms median |
| `pour similar 90747921ffa282a9` | First imported save, 499 results | 7.747 ms median |
| `pour board show gallery` | All 500 items | 6.296 ms median |
| `pour search QUERY --kind save --limit 20` | 30 misspelled queries, 20 results each | 6.627 ms median |
| `pour sheet sample --out sample.png --theme light --cols 5 --palette` | 50 saves, 2400 × 3960 PNG | 369.882 ms |
| `pour bundle create` | 50 saves, 1,723,774-byte archive | 9.796 ms |
| `pour bundle import` | Same archive into an empty library | 70.372 ms |
| `pour export --static` | One public board with those 50 saves | 90.396 ms |

Each timed command starts a new process with no daemon. Python measures through process exit and stdout collection with `perf_counter`. JSON parsing and verification happen afterward. OS caches stay intact. Each ordinary query reports the median of 10 runs against the 500-item SQLite index. Fuzzy search uses the same index and pools 10 runs each of `lettrepress register`, `cermaic vessel` and `architecutral shadow`, verifying the expected subject in all 20 returned titles. The engine reads records from SQLite, then filters and ranks in memory.

The generator uses seed 21 and fills each image with a different 12 × 9 grid of colored tiles. These compressible images exercise real decoding and resizing. Photographs and larger originals will have different costs. The timed import includes SHA-256, five OkLab swatches, a 64-bit dHash, 400 × 300 and 960 × 720 PNG previews, board persistence and SQLite indexing. Generation and board creation happen beforehand.

Import, sheet render, bundle operations and static export each run once. The script builds a second board from the first 50 files after query timing. Sheet time includes loading those saves, rendering and writing the PNG with a palette strip. The script checks the PNG header and dimensions, compares the restored bundle items with the originals and checks the exported blob and thumbnail sets.

## Offscreen Rune run

An earlier `--rune` run measured **0.886 ms p50 and 1.809 ms p95** for 120 Wall pans at 1280 × 800, scale 1 and 100% zoom. A separate library held one real preview and 4,095 synthetic metadata entries with varying heights. The script checks the inspector’s 4,096-result count, frame acknowledgements and camera movement.

```sh
(cd app && cargo build --locked --release -j 4)
./tools/bench --rune
```

Each sample times a wheel event over a Unix socket through Rune’s `awaitFrame` reply. The p95 uses nearest rank. This measures offscreen interaction latency including inspector overhead. It does not measure physical display refresh or decoding 4,096 distinct images.

## Earlier UI stress runs

The [issue #9 verification record](https://github.com/wlkr-si/pour/issues/9#issuecomment-8110833689) reports these separate UI runs.

| Surface | Workload | Reported result |
| --- | --- | --- |
| Rune | 4,096 entries, four quadrants | Offscreen pan p95 below 8.33 ms, 32–39 mounted cards, zero overlaps |
| Chromium | 10,000 saves, four quadrants | 60 fps, 25–26 mounted cards, zero overlaps |

The original `rune-spatial-4096.log` records layout and camera positions. The separate `rune-spatial-performance.log` times a 15-result scene. Chromium’s figure comes from the issue record.
