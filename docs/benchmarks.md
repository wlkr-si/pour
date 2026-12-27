# Pour benchmarks

On an Apple M1 Max with 64 GB RAM and macOS, Pour rendered a 1600 × 900 semantic UI theme card from 50 saves in **21.757 ms median** for dark and **21.855 ms median** for light across ten runs each.

## Reproduce the run

From the repository root, use Bash, Python 3 with SQLite and zlib, and the project's Blood toolchain. Build once, then measure.

```sh
POUR_JOBS=4 ./tools/check --core
./tools/bench
```

Run `./tools/bench` directly if `build/pour` is already available. Use `POUR_BIN=/path/to/pour ./tools/bench` to measure another build. [`tools/bench`](../tools/bench) copies the CLI, web assets and bundled Geist Regular font into a private `/tmp/pour-bench.*` directory. It checks the executable copy against its source before execution, uses disposable libraries and removes the directory on exit. The run needs no network or existing library.

## Local results from tools/bench

Measured 2026-12-27 with the v1.15 CLI at revision `1ed082e`, a development build reporting Pour 0.1.0. These are observations from one run on a busy shared workstation. Build revisions, system load and filesystem caches affect the results.

| Operation | Workload | Result |
| --- | --- | ---: |
| `build/pour` | CLI executable copied for the run | 13,006,913 bytes |
| `app/target/release/Pour` | Size of the release Rune executable on disk | 36,627,792 bytes |
| `pour --version` | 15 fresh processes | 3.798 ms median |
| `pour status --json` | 15 fresh processes, initialized empty library | 4.038 ms median |
| `pour color '#98904a' --json` | One color, five harmonies, no library | 3.670 ms median |
| `pour font geist-400.ttf --out font-dark-0.png --theme dark` | 72,916-byte Geist Regular, 792 glyphs, 1600 × 900 PNG, no library | 17.586 ms median |
| `pour font geist-400.ttf --out font-light-0.png --theme light` | Same font, 1600 × 900 PNG, no library | 18.158 ms median |
| `pour sample 'images/000 Letterpress Register.png' --json` | One 480 × 360 PNG, five swatches, no library | 5.381 ms median |
| `pour import images --from folder --board gallery` | 500 unique 480 × 360 RGB PNGs | 4.352 s · 114.89 images/s |
| `pour import --css theme.css --board imported` | 20 tokens, 527-byte CSS file, 10 fresh libraries | 28.258 ms median |
| `pour import --tokens theme.tokens.json --board imported` | The same 20 tokens, 1,981-byte DTCG JSON file, 10 fresh libraries | 28.177 ms median |
| `pour search --color '#dc1f3a'` | 393 results | 8.116 ms median |
| `pour search --mood warm` | 49 results | 7.054 ms median |
| `pour similar 90747921ffa282a9` | First imported save, 499 results | 8.264 ms median |
| `pour board show gallery` | All 500 items | 7.118 ms median |
| `pour search QUERY --kind save --limit 20` | 30 misspelled queries, 20 results each | 7.070 ms median |
| `pour cluster gallery --by color --groups 4` | 500 saves in four groups | 7.031 ms median |
| `pour cluster gallery --by visual --groups 4` | 500 saves in four groups | 7.058 ms median |
| `pour audit gallery --json` | 500 saves with palette and metadata checks | 34.971 ms median |
| `pour facets --json` | One board with 500 landscape saves | 6.535 ms median |
| `pour stats --out taste-dark-0.png --theme dark` | 500 saves, 1600 × 900 Taste Card | 26.494 ms median |
| `pour stats --out taste-light-0.png --theme light` | 500 saves, 1600 × 900 Taste Card | 25.623 ms median |
| `pour sheet sample --out sample.png --theme light --cols 5 --palette` | 50 saves, 2400 × 3960 PNG | 381.973 ms |
| `pour palette sample --out palette.png --theme light` | Five swatches from 50 saves, 1600 × 900 PNG | 18.332 ms |
| `pour palette --all --out library-palette-dark-0.png --theme dark` | Two boards, 550 items, six swatches, 1600 × 900 PNG | 19.812 ms median |
| `pour palette --all --out library-palette-light-0.png --theme light` | Two boards, 550 items, six swatches, 1600 × 900 PNG | 20.569 ms median |
| `pour palette sample --cvd --out cvd-dark-0.png --theme dark` | 50 saves, four rows of five swatches, 1600 × 900 PNG | 18.094 ms median |
| `pour palette sample --cvd --out cvd-light-0.png --theme light` | 50 saves, four rows of five swatches, 1600 × 900 PNG | 18.241 ms median |
| `pour theme sample --out theme-dark-0.png --theme dark` | 50 saves, both modes, 1600 × 900 PNG | 21.757 ms median |
| `pour theme sample --out theme-light-0.png --theme light` | 50 saves, both modes, 1600 × 900 PNG | 21.855 ms median |
| `pour contrast sample --out contrast-dark-0.png --theme dark` | 50 saves, 56 pairs, 1600 × 900 PNG | 19.741 ms median |
| `pour contrast sample --out contrast-light-0.png --theme light` | 50 saves, 56 pairs, 1600 × 900 PNG | 19.986 ms median |
| `pour palette-diff gallery sample` | 500-save and 50-save boards, nearest swatches in both directions | 6.893 ms median |
| `pour palette-diff gallery sample --out palette-diff-dark-0.png --theme dark` | 500-save and 50-save boards, 1600 × 900 PNG | 20.325 ms median |
| `pour palette-diff gallery sample --out palette-diff-light-0.png --theme light` | 500-save and 50-save boards, 1600 × 900 PNG | 20.143 ms median |
| `pour flow sheet sample study --out storyboard.png --theme light --cols 5` | Five annotated steps, 2400 × 1178 PNG | 47.051 ms |
| `pour digest --days 7 --out digest-dark-0.png --theme dark` | Two boards, 550 saves and one flow, 1600 × 900 PNG | 43.189 ms median |
| `pour digest --days 7 --out digest-light-0.png --theme light` | Two boards, 550 saves and one flow, 1600 × 900 PNG | 44.300 ms median |
| `pour deck sample --out deck-dark-0 --format portrait --theme dark` | 50 saves and one flow, ten 1080 × 1350 PNGs | 233.712 ms median |
| `pour deck sample --out deck-light-0 --format portrait --theme light` | 50 saves and one flow, ten 1080 × 1350 PNGs | 234.461 ms median |
| `pour export --single-file sample --out handoff-dark-0.html --theme dark` | 50 saves and one flow, 502,362-byte HTML | 16.399 ms median |
| `pour export --single-file sample --out handoff-light-0.html --theme light` | 50 saves and one flow, 502,363-byte HTML | 16.147 ms median |
| `pour export sample --slideshow slideshow-dark-0.html --theme dark` | 28 slides, 24 of 50 saves, one flow, 797,875-byte HTML | 28.668 ms median |
| `pour export sample --slideshow slideshow-light-0.html --theme light` | 28 slides, 24 of 50 saves, one flow, 797,871-byte HTML | 27.629 ms median |
| `pour export --pdf sample --out lookbook-light-0.pdf --theme light` | 50 saves and one flow, seven pages, 1,088,065 bytes | 365.962 ms median |
| `pour export --pdf sample --out lookbook-dark-0.pdf --theme dark` | 50 saves and one flow, seven pages, 1,089,385 bytes | 358.613 ms median |
| `pour export --svg sample --out vector-dark-0.svg --theme dark` | 1600 × 3790, 18 of 50 saves, 184,565-byte SVG | 10.792 ms median |
| `pour export --svg sample --out vector-light-0.svg --theme light` | 1600 × 3790, 18 of 50 saves, 184,565-byte SVG | 10.321 ms median |
| `pour styleguide sheet specimens --out specimen-dark-0.png --theme dark` | One style guide, 2400 × 2001 PNG | 40.201 ms median |
| `pour styleguide sheet specimens --out specimen-light-0.png --theme light` | One style guide, 2400 × 2001 PNG | 40.769 ms median |
| `pour portfolio --out portfolio-dark-0.png --theme dark` | Three boards, 550 saves, 2400 × 1382 PNG | 61.191 ms median |
| `pour portfolio --out portfolio-light-0.png --theme light` | Three boards, 550 saves, 2400 × 1382 PNG | 60.530 ms median |
| `pour export --markdown vault-0 --json` | Three boards, 500 unique assets, 10 fresh vaults | 131.027 ms median |
| `pour bundle create` | 50 saves and one flow, 1,729,843-byte archive | 11.591 ms |
| `pour bundle import` | Same archive into an empty library | 67.245 ms |
| `pour export --static` | One public board with those 50 saves and one flow | 93.166 ms |

Each timed command starts a new process with no daemon. Python measures through process exit and stdout collection with `perf_counter`. JSON parsing and verification happen afterward. OS caches stay intact. Each ordinary query reports the median of 10 runs against the 500-item SQLite index. Fuzzy search uses the same index and pools 10 runs each of `lettrepress register`, `cermaic vessel` and `architecutral shadow`, verifying the expected subject in all 20 returned titles. The engine reads records from SQLite, then filters and ranks in memory.

The generator uses seed 21 and fills each image with a different 12 × 9 grid of colored tiles. These compressible images exercise real decoding and resizing. Photographs and larger originals will have different costs. The timed import includes SHA-256, five OkLab swatches, a 64-bit dHash, 400 × 300 and 960 × 720 PNG previews, board persistence and SQLite indexing. Generation and board creation happen beforehand.

The token import benchmarks export the same style guide to both formats before timing. It has six colors, two font families, four type sizes, two corner radii and six spacing values. Each import starts with a freshly initialized library and includes parsing the file, creating the board and saving and indexing the style guide. The script checks all 20 values in the receipt and reads the saved board back after each timed run.

Standalone image sampling runs ten times on the first generated PNG with `POUR_HOME` set to an absent directory. Timing includes decoding, computing dHash and five swatches, and returning JSON. The script checks the dimensions, hash range, swatch count and absence of a library.

Standalone color inspection runs ten times on `#98904a` with the same absent library path. Timing includes parsing the color, calculating OkLab, OkLCh, contrast, simulations and harmonies, and returning JSON. The script checks the normalized hex, contrast grades, simulation and harmony counts, and absence of a library.

Font Spec Card export uses the bundled Geist Regular TTF and an absent library path. Each theme writes ten fresh PNGs. Timing includes reading the font, parsing its metadata, rendering the card and writing it. The script compares export metadata with a JSON-only inspection and checks the dimensions, end marker and absence of a library.

Each clustering mode runs ten times with JSON output. The script checks that the four groups cover every save once. Each Taste Card theme runs ten times with a fresh output filename and JSON output. The render timing includes computing the library analytics, rendering and writing the PNG. The script checks each card's analytics against a separate `stats` read.

The board audit runs ten times against the 500-save `gallery` board. Timing includes loading the board, checking contrast and save metadata, and returning the JSON findings. The script checks the score range, palette checks and finding counts.

The library facet benchmark runs ten times after importing `gallery` and before creating the other boards. Timing includes loading the library, tallying the facets and returning JSON. The script checks the board, item and flow totals and the exact kind, orientation and visibility counts.

Library palette export runs ten times per theme with fresh PNG filenames after populating `gallery` with 500 saves and `sample` with the first 50. Timing includes reading both boards, aggregating their saved colors, rendering six swatches and writing the PNG. The script checks the export against a JSON-only palette and verifies each PNG's dimensions and end marker.

Each CVD specimen theme runs ten times against the 50-save `sample` board with JSON output and a fresh PNG filename. Timing includes extracting the palette, simulating the three color-vision modes, rendering all four rows and writing the PNG. The script verifies the PNG dimensions and checks the export's swatches and collisions against a separate simulation without an export.

Palette diff runs ten times with JSON output against `gallery` and `sample`, then ten times per theme with a fresh PNG filename. Timing includes reading both boards, extracting their palettes and matching swatches in both directions. Export runs also include rendering and writing the PNG. The script checks both themes against the JSON-only comparison and verifies the PNG dimensions and end marker.

Semantic UI theme export writes ten fresh PNGs per theme from the 50 saves on `sample`. Timing includes deriving both sets of colors, checking contrast, rendering both previews and writing the card. The script compares each receipt with the JSON-only report and checks the PNG dimensions and end marker.

Each contrast matrix theme runs ten times against `sample` with a fresh PNG filename. Timing includes extracting the palette, grading the 56 ordered pairs, rendering the matrix and writing the PNG. The script checks the PNG dimensions and compares each receipt with a separate JSON-only contrast report.

Weekly digest export runs ten times per theme with a fresh PNG filename. The seven-day window covers both boards after creating the five-step flow on `sample`. Timing includes reading recent items, tallying activity, rendering the card and writing the PNG. The script checks the dimensions and end marker and compares each receipt with the JSON-only digest.

Portrait deck export writes ten fresh directories per theme from `sample`. Each contains a cover, a palette, six save grids, a flow slide and closing credits. Timing includes reading the saves and flow, rendering the slides and writing all ten PNGs. The script checks the JSON receipt, the exact filenames and each PNG's dimensions and end marker.

Single-file export writes ten fresh HTML files per theme from the `sample` board with 50 saves and one five-step flow. Timing includes reading and embedding the PNG previews, rendering the HTML and writing the file. The script checks each file's byte count, Content Security Policy and embedded preview count against the workload.

Slideshow export writes ten fresh HTML files per theme. Each presentation includes a cover, palette, the first 24 saves and two slides for the five-step flow. Timing includes embedding previews and writing the interactive document. The script checks the receipt, slide count, embedded previews, Content Security Policy and byte count.

PDF export writes ten fresh US Letter lookbooks per theme from the same board. Timing includes reading saved previews, rendering six gallery pages and one storyboard page, compressing the images and writing the PDF. The script checks the page and byte counts, PDF 1.4 header, cross-reference table and end marker.

SVG export writes ten fresh files per theme from the 50-save `sample` board. Timing includes reading the board, rendering vector shapes and text, embedding PNG previews for the first 18 saves and writing the file. After timing, the script parses each SVG as XML and checks the receipt, dimensions, byte count and embedded preview count.

Each Specimen Poster theme runs ten times with a fresh output filename. Before timing, the script imports one style guide with six colors, two font families, four type sizes, two radii and six spacing values. The measurement includes reading that board, rendering the poster and writing the PNG. The script checks each response and the PNG dimensions.

The portfolio benchmark uses `--boards gallery,sample,specimens` in both themes and writes ten fresh PNGs per theme. Timing includes reading the library, computing totals and the palette, rendering the three board cards and writing the PNG. Each response is checked for the selected order, library totals and palette size. Each PNG is checked for its dimensions and end marker.

Markdown export runs ten times against the complete benchmark library. `gallery` contains 500 saves, `sample` repeats the first 50 originals and adds one flow, and `specimens` holds one style guide. The script creates a fresh empty destination before each `pour export --markdown` invocation. Timing includes rendering the Markdown, verifying the original hashes and copying the deduplicated media. Each result is checked for the three linked board files and the exact set of 500 asset filenames.

Folder import, the contact sheet, palette card, storyboard, both bundle operations and static export run once. The script builds the `sample` board from the first 50 images after query timing. It uses those saves for the contact sheet and palette card, then creates the `study` flow from the first five saves on that board, with a screen name, caption and interaction on each step. The render timings include loading the source, rendering and writing the PNG. The script checks each output's header, dimensions and end marker. It compares restored items and flow with the originals and checks the exported blob and thumbnail sets.

## Offscreen Rune run

The v1.12 Rune audit for [#109](https://github.com/wlkr-si/pour/issues/109) (commit `e530560`) measured **0.687 ms p50 and 1.203 ms p95** on a reindexed board of 4,096 saves. The dark Wall ran at 1280 × 800 and scale 1. The board held one real preview and 4,095 synthetic metadata entries with varying heights. The inspector confirmed 4,096 results before and after panning, camera movement and all 120 frame presentations.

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
