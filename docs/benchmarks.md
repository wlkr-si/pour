# Pour benchmarks

On Apple M1 Max, 64 GB RAM, macOS, Pour imported 500 generated PNGs in **4.564 seconds**. Median query times ranged from **6.230 to 7.220 ms**, including CLI startup and JSON output.

## Reproduce the run

From the repository root, use Bash, Python 3 with SQLite and zlib, the project’s Blood toolchain and the pinned Rune dependencies. Build once, then measure.

```sh
POUR_JOBS=4 ./tools/check --core
(cd app && cargo build --locked --release -j 4)
./tools/bench --rune
```

For CLI measurements alone, run [`./tools/bench`](../tools/bench). The desktop build is optional in that mode. Set `POUR_BIN` to measure another CLI executable. The script copies the CLI, web assets and, for `--rune`, the desktop executable into a private `/tmp/pour-bench.*` directory. It checks each copied binary against its source before execution, uses disposable libraries and removes the directory on exit. No network or personal library is required.

## Local results from tools/bench

Measured 2026-12-26 with a development build reporting Pour 0.1.0. These are observations from one run on a shared workstation. Build revisions, system load and filesystem caches affect the results.

| Operation | Workload | Result |
| --- | --- | ---: |
| `build/pour` | Optimized CLI executable | 11,271,537 bytes |
| `app/target/release/Pour` | Release Rune executable | 34,357,200 bytes |
| `pour --version` | 15 fresh processes | 3.612 ms median |
| `pour status --json` | 15 fresh processes, initialized empty library | 3.668 ms median |
| `pour import images --from folder --board gallery` | 500 unique 480 × 360 RGB PNGs | 4.564 s · 109.54 images/s |
| `pour search --color '#dc1f3a'` | 393 results | 7.106 ms median |
| `pour search --mood warm` | 49 results | 6.230 ms median |
| `pour similar 90747921ffa282a9` | First imported save, 499 results | 7.220 ms median |
| `pour board show gallery` | All 500 items | 6.528 ms median |
| `pour bundle create` | 50 saves, 1,722,984-byte archive | 9.686 ms |
| `pour bundle import` | Same archive into an empty library | 65.861 ms |
| `pour export --static` | One public board with those 50 saves | 90.493 ms |

Each timed command starts a new process. Python measures elapsed time through process exit and stdout collection with `perf_counter`. JSON parsing and verification happen afterward. Cold start here means a fresh process with no running daemon. OS caches stay intact. Queries use `--json` and report the median of 10 runs against the same 500-item SQLite index. The engine reads records from SQLite, then filters and ranks in memory.

The generator uses seed 21 and fills each image with a different 12 × 9 grid of colored tiles. These compressible images exercise real decoding and resizing. Photographs and larger originals will have different costs. The timed import includes SHA-256, five OkLab swatches, a 64-bit dHash, 400 × 300 and 960 × 720 PNG previews, board persistence and SQLite indexing. Generation and board creation happen beforehand.

Import, bundle operations and static export each run once. The script checks unique hashes, visual metadata, preview dimensions and indexed hashes. It prepares a second board from the first 50 files after query timing, compares the restored items with the originals, then checks the exported blob and thumbnail sets. The visibility change affects only the disposable library.

## Offscreen Rune run

The optional `--rune` phase measured **0.886 ms p50 and 1.809 ms p95** for 120 Wall pans at 1280 × 800, scale 1 and 100% zoom. A separate library held one real preview and 4,095 synthetic metadata entries with varying heights. The script checks the inspector’s 4,096-result count, frame acknowledgements and camera movement.

Each sample times a wheel event over a Unix socket through Rune’s `awaitFrame` reply. The p95 uses nearest rank. This measures offscreen interaction latency including inspector overhead. It does not measure physical display refresh or decoding 4,096 distinct images.

## Earlier UI stress runs

The [issue #9 verification record](https://github.com/wlkr-si/pour/issues/9#issuecomment-8110833689) reports these separate UI runs.

| Surface | Workload | Reported result |
| --- | --- | --- |
| Rune | 4,096 entries, four quadrants | Offscreen pan p95 below 8.33 ms, 32–39 mounted cards, zero overlaps |
| Chromium | 10,000 saves, four quadrants | 60 fps, 25–26 mounted cards, zero overlaps |

The original `rune-spatial-4096.log` records layout and camera positions. The separate `rune-spatial-performance.log` times a 15-result scene. The 4,096-entry percentiles above come from the new `--rune` run. Chromium’s figure comes from the issue record and is outside this script.
