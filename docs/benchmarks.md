# Pour benchmarks

On an Apple M1 Max with 64 GB RAM and macOS, Pour imported 500 generated PNGs in **4.484 seconds** and exported a Markdown vault with three boards and 500 unique assets in **122.254 ms median**. Creator Portfolio Showcase Posters rendered in **57.608 ms median** for dark and **56.632 ms median** for light.

## Reproduce the run

From the repository root, use Bash, Python 3 with SQLite and zlib, and the project's Blood toolchain. Build once, then measure.

```sh
POUR_JOBS=4 ./tools/check --core
./tools/bench
```

Run `./tools/bench` directly if `build/pour` is already available. Use `POUR_BIN=/path/to/pour ./tools/bench` to measure another build. [`tools/bench`](../tools/bench) copies the CLI and web assets into a private `/tmp/pour-bench.*` directory. It checks the copy against its source before execution, uses disposable libraries and removes the directory on exit. The run needs no network or existing library.

## Local results from tools/bench

Measured 2026-12-27 with a development build reporting Pour 0.1.0. These are observations from one run on a shared workstation. Build revisions, system load and filesystem caches affect the results.

| Operation | Workload | Result |
| --- | --- | ---: |
| `build/pour` | CLI executable copied for the run | 12,494,561 bytes |
| `app/target/release/Pour` | Release Rune executable on disk | 35,915,104 bytes |
| `pour --version` | 15 fresh processes | 3.531 ms median |
| `pour status --json` | 15 fresh processes, initialized empty library | 3.614 ms median |
| `pour import images --from folder --board gallery` | 500 unique 480 × 360 RGB PNGs | 4.484 s · 111.50 images/s |
| `pour search --color '#dc1f3a'` | 393 results | 6.963 ms median |
| `pour search --mood warm` | 49 results | 6.153 ms median |
| `pour similar 90747921ffa282a9` | First imported save, 499 results | 7.411 ms median |
| `pour board show gallery` | All 500 items | 6.553 ms median |
| `pour search QUERY --kind save --limit 20` | 30 misspelled queries, 20 results each | 6.239 ms median |
| `pour cluster gallery --by color --groups 4` | 500 saves in four groups | 6.579 ms median |
| `pour cluster gallery --by visual --groups 4` | 500 saves in four groups | 6.758 ms median |
| `pour stats --out taste-dark-0.png --theme dark` | 500 saves, 1600 × 900 Taste Card | 23.736 ms median |
| `pour stats --out taste-light-0.png --theme light` | 500 saves, 1600 × 900 Taste Card | 23.222 ms median |
| `pour sheet sample --out sample.png --theme light --cols 5 --palette` | 50 saves, 2400 × 3960 PNG | 383.614 ms |
| `pour palette sample --out palette.png --theme light` | Five swatches from 50 saves, 1600 × 900 PNG | 15.679 ms |
| `pour flow sheet sample study --out storyboard.png --theme light --cols 5` | Five annotated steps, 2400 × 1178 PNG | 45.849 ms |
| `pour styleguide sheet specimens --out specimen-dark-0.png --theme dark` | One style guide, 2400 × 2001 PNG | 36.622 ms median |
| `pour styleguide sheet specimens --out specimen-light-0.png --theme light` | One style guide, 2400 × 2001 PNG | 36.020 ms median |
| `pour portfolio --out portfolio-dark-0.png --theme dark` | Three boards, 550 saves, 2400 × 1382 PNG | 57.608 ms median |
| `pour portfolio --out portfolio-light-0.png --theme light` | Three boards, 550 saves, 2400 × 1382 PNG | 56.632 ms median |
| `pour export --markdown vault-0 --json` | Three boards, 500 unique assets, 10 fresh vaults | 122.254 ms median |
| `pour bundle create` | 50 saves and one flow, 1,729,843-byte archive | 11.410 ms |
| `pour bundle import` | Same archive into an empty library | 68.860 ms |
| `pour export --static` | One public board with those 50 saves and one flow | 89.816 ms |

Each timed command starts a new process with no daemon. Python measures through process exit and stdout collection with `perf_counter`. JSON parsing and verification happen afterward. OS caches stay intact. Each ordinary query reports the median of 10 runs against the 500-item SQLite index. Fuzzy search uses the same index and pools 10 runs each of `lettrepress register`, `cermaic vessel` and `architecutral shadow`, verifying the expected subject in all 20 returned titles. The engine reads records from SQLite, then filters and ranks in memory.

The generator uses seed 21 and fills each image with a different 12 × 9 grid of colored tiles. These compressible images exercise real decoding and resizing. Photographs and larger originals will have different costs. The timed import includes SHA-256, five OkLab swatches, a 64-bit dHash, 400 × 300 and 960 × 720 PNG previews, board persistence and SQLite indexing. Generation and board creation happen beforehand.

Each clustering mode runs ten times with JSON output. The script checks that the four groups cover every save once. Each Taste Card theme runs ten times with a fresh output filename and JSON output. The render timing includes computing the library analytics, rendering and writing the PNG. The script checks each card's analytics against a separate `stats` read.

Each Specimen Poster theme runs ten times with a fresh output filename. Before timing, the script imports one style guide with six colors, two font families, four type sizes, two radii and six spacing values. The measurement includes reading that board, rendering the poster and writing the PNG. The script checks each response and the PNG dimensions.

The portfolio benchmark uses `--boards gallery,sample,specimens` in both themes and writes ten fresh PNGs per theme. Timing includes reading the library, computing totals and the palette, rendering the three board cards and writing the PNG. Each response is checked for the selected order, library totals and palette size. Each PNG is checked for its dimensions and end marker.

Markdown export runs ten times against the complete benchmark library. `gallery` contains 500 saves, `sample` repeats the first 50 originals and adds one flow, and `specimens` holds one style guide. The script creates a fresh empty destination before each `pour export --markdown` invocation. Timing includes rendering the Markdown, verifying the original hashes and copying the deduplicated media. Each result is checked for the three linked board files and the exact set of 500 asset filenames.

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
