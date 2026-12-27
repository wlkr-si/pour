# Pour benchmarks

On an Apple M1 Max with 64 GB RAM and macOS, Pour imported 500 generated PNGs in **4.463 seconds**. On that board, color clustering took **6.209 ms median** and visual clustering took **6.556 ms median**. The CLI rendered a 1600 × 900 Taste Card from the same library in **23.185 ms median** in dark and **23.119 ms median** in light.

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
| `build/pour` | CLI executable | 12,098,097 bytes |
| `app/target/release/Pour` | Release Rune executable on disk | 35,517,792 bytes |
| `pour --version` | 15 fresh processes | 3.642 ms median |
| `pour status --json` | 15 fresh processes, initialized empty library | 3.982 ms median |
| `pour import images --from folder --board gallery` | 500 unique 480 × 360 RGB PNGs | 4.463 s · 112.03 images/s |
| `pour search --color '#dc1f3a'` | 393 results | 7.464 ms median |
| `pour search --mood warm` | 49 results | 6.443 ms median |
| `pour similar 90747921ffa282a9` | First imported save, 499 results | 7.205 ms median |
| `pour board show gallery` | All 500 items | 6.182 ms median |
| `pour search QUERY --kind save --limit 20` | 30 misspelled queries, 20 results each | 6.046 ms median |
| `pour cluster gallery --by color --groups 4` | 500 saves in four groups | 6.209 ms median |
| `pour cluster gallery --by visual --groups 4` | 500 saves in four groups | 6.556 ms median |
| `pour stats --out taste-dark-0.png --theme dark` | 500 saves, 1600 × 900 Taste Card | 23.185 ms median |
| `pour stats --out taste-light-0.png --theme light` | 500 saves, 1600 × 900 Taste Card | 23.119 ms median |
| `pour sheet sample --out sample.png --theme light --cols 5 --palette` | 50 saves, 2400 × 3960 PNG | 372.648 ms |
| `pour palette sample --out palette.png --theme light` | Five swatches from 50 saves, 1600 × 900 PNG | 16.126 ms |
| `pour flow sheet sample study --out storyboard.png --theme light --cols 5` | Five annotated steps, 2400 × 1178 PNG | 47.326 ms |
| `pour bundle create` | 50 saves and one flow, 1,729,843-byte archive | 9.937 ms |
| `pour bundle import` | Same archive into an empty library | 70.905 ms |
| `pour export --static` | One public board with those 50 saves and one flow | 88.992 ms |

Each timed command starts a new process with no daemon. Python measures through process exit and stdout collection with `perf_counter`. JSON parsing and verification happen afterward. OS caches stay intact. Each ordinary query reports the median of 10 runs against the 500-item SQLite index. Fuzzy search uses the same index and pools 10 runs each of `lettrepress register`, `cermaic vessel` and `architecutral shadow`, verifying the expected subject in all 20 returned titles. The engine reads records from SQLite, then filters and ranks in memory.

The generator uses seed 21 and fills each image with a different 12 × 9 grid of colored tiles. These compressible images exercise real decoding and resizing. Photographs and larger originals will have different costs. The timed import includes SHA-256, five OkLab swatches, a 64-bit dHash, 400 × 300 and 960 × 720 PNG previews, board persistence and SQLite indexing. Generation and board creation happen beforehand.

Each clustering mode runs ten times with JSON output. The script checks that the four groups cover every save once. Each Taste Card theme runs ten times with a fresh output filename and JSON output. The render timing includes computing the library analytics, rendering and writing the PNG. The script checks each card's analytics against a separate `stats` read.

Import, the contact sheet, palette card, storyboard, both bundle operations and static export run once. The script builds the `sample` board from the first 50 images after query timing. It uses those saves for the contact sheet and palette card, then creates the `study` flow from the first five saves on that board, with a screen name, caption and interaction on each step. The render timings include loading the source, rendering and writing the PNG. The script checks each output's header, dimensions and end marker. It compares restored items and flow with the originals and checks the exported blob and thumbnail sets.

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
