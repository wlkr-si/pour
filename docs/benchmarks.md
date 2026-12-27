# Pour benchmarks

On an Apple M1 Max with 64 GB RAM and macOS, Pour rendered a 1600 × 900 color-vision specimen from 50 saves in **16.649 ms median** for dark and **16.719 ms median** for light. Comparing palettes from boards with 500 and 50 saves took **6.988 ms median**.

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
| `build/pour` | CLI executable copied for the run | 12,527,649 bytes |
| `app/target/release/Pour` | Release Rune executable on disk | 35,998,384 bytes |
| `pour --version` | 15 fresh processes | 3.649 ms median |
| `pour status --json` | 15 fresh processes, initialized empty library | 3.675 ms median |
| `pour import images --from folder --board gallery` | 500 unique 480 × 360 RGB PNGs | 4.357 s · 114.76 images/s |
| `pour search --color '#dc1f3a'` | 393 results | 6.468 ms median |
| `pour search --mood warm` | 49 results | 5.620 ms median |
| `pour similar 90747921ffa282a9` | First imported save, 499 results | 7.001 ms median |
| `pour board show gallery` | All 500 items | 6.001 ms median |
| `pour search QUERY --kind save --limit 20` | 30 misspelled queries, 20 results each | 5.819 ms median |
| `pour cluster gallery --by color --groups 4` | 500 saves in four groups | 6.245 ms median |
| `pour cluster gallery --by visual --groups 4` | 500 saves in four groups | 6.157 ms median |
| `pour audit gallery --json` | 500 saves with palette and metadata checks | 32.830 ms median |
| `pour stats --out taste-dark-0.png --theme dark` | 500 saves, 1600 × 900 Taste Card | 22.809 ms median |
| `pour stats --out taste-light-0.png --theme light` | 500 saves, 1600 × 900 Taste Card | 22.774 ms median |
| `pour sheet sample --out sample.png --theme light --cols 5 --palette` | 50 saves, 2400 × 3960 PNG | 370.918 ms |
| `pour palette sample --out palette.png --theme light` | Five swatches from 50 saves, 1600 × 900 PNG | 15.446 ms |
| `pour palette sample --cvd --out cvd-dark-0.png --theme dark` | 50 saves, four rows of five swatches, 1600 × 900 PNG | 16.649 ms median |
| `pour palette sample --cvd --out cvd-light-0.png --theme light` | 50 saves, four rows of five swatches, 1600 × 900 PNG | 16.719 ms median |
| `pour palette-diff gallery sample` | 500-save and 50-save boards, nearest swatches in both directions | 6.988 ms median |
| `pour flow sheet sample study --out storyboard.png --theme light --cols 5` | Five annotated steps, 2400 × 1178 PNG | 47.323 ms |
| `pour export --single-file sample --out handoff-dark-0.html --theme dark` | 50 saves and one flow, 502,362-byte HTML | 15.020 ms median |
| `pour export --single-file sample --out handoff-light-0.html --theme light` | 50 saves and one flow, 502,363-byte HTML | 15.290 ms median |
| `pour styleguide sheet specimens --out specimen-dark-0.png --theme dark` | One style guide, 2400 × 2001 PNG | 36.630 ms median |
| `pour styleguide sheet specimens --out specimen-light-0.png --theme light` | One style guide, 2400 × 2001 PNG | 36.657 ms median |
| `pour portfolio --out portfolio-dark-0.png --theme dark` | Three boards, 550 saves, 2400 × 1382 PNG | 56.772 ms median |
| `pour portfolio --out portfolio-light-0.png --theme light` | Three boards, 550 saves, 2400 × 1382 PNG | 56.864 ms median |
| `pour export --markdown vault-0 --json` | Three boards, 500 unique assets, 10 fresh vaults | 127.448 ms median |
| `pour bundle create` | 50 saves and one flow, 1,729,843-byte archive | 18.571 ms |
| `pour bundle import` | Same archive into an empty library | 70.931 ms |
| `pour export --static` | One public board with those 50 saves and one flow | 88.579 ms |

Each timed command starts a new process with no daemon. Python measures through process exit and stdout collection with `perf_counter`. JSON parsing and verification happen afterward. OS caches stay intact. Each ordinary query reports the median of 10 runs against the 500-item SQLite index. Fuzzy search uses the same index and pools 10 runs each of `lettrepress register`, `cermaic vessel` and `architecutral shadow`, verifying the expected subject in all 20 returned titles. The engine reads records from SQLite, then filters and ranks in memory.

The generator uses seed 21 and fills each image with a different 12 × 9 grid of colored tiles. These compressible images exercise real decoding and resizing. Photographs and larger originals will have different costs. The timed import includes SHA-256, five OkLab swatches, a 64-bit dHash, 400 × 300 and 960 × 720 PNG previews, board persistence and SQLite indexing. Generation and board creation happen beforehand.

Each clustering mode runs ten times with JSON output. The script checks that the four groups cover every save once. Each Taste Card theme runs ten times with a fresh output filename and JSON output. The render timing includes computing the library analytics, rendering and writing the PNG. The script checks each card's analytics against a separate `stats` read.

The board audit runs ten times against the 500-save `gallery` board. Timing includes loading the board, checking contrast and save metadata, and returning the JSON findings. The script checks the score range, palette checks and finding counts.

Each CVD specimen theme runs ten times against the 50-save `sample` board with JSON output and a fresh PNG filename. Timing includes extracting the palette, simulating the three color-vision modes, rendering all four rows and writing the PNG. The script verifies the PNG dimensions and checks the export's swatches and collisions against a separate simulation without an export. Palette diff runs ten times with JSON output against `gallery` and `sample`. Timing includes reading both boards, extracting their palettes and matching swatches in both directions.

Single-file export writes ten fresh HTML files per theme from the `sample` board with 50 saves and one five-step flow. Timing includes reading and embedding the PNG previews, rendering the HTML and writing the file. The script checks each file's byte count, Content Security Policy and embedded preview count against the workload.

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
