# Pour

Pour is a local-first visual reference library for screenshots, artwork, UI flows and style guides. The Blood engine stores your library in plain folders with a rebuildable SQLite index. Use the native Rune GPU desktop app, the CLI or a coding agent without creating an account.

Publish selected boards through the decentralized [Open Pour Protocol](docs/protocol.md). Your live or static node serves its own media. The registry at [pour.sh](https://pour.sh) resolves `pour.sh/@handle` profiles to creator nodes and indexes public boards for discovery.

## What's in v1.14

- Select a pin in Rune’s Pinboard and nudge it with the arrow keys. Hold Shift for larger steps, turn on **Snap 24px** to align pins and watch the live X/Y coordinates. Press **0** or choose **Fit** to fit the board in view. **Reset layout** rearranges the pins.
- Browse the masonry wall and annotate ordered UI flows. Capture images, screenshots, quotes and computed styles with [Chromium Clipper v1.0](#chromium-clipper-v10).
- Search by text, OkLab color or visual similarity. Promote a query and its filters to a private live smart board with `pour search --save-smart`.
- Choose **Inspect font** in Rune’s command palette to open the Font Inspector Studio. Enter a TTF or OTF path to see the font’s weight on a 100–900 ruler and browse its OpenType tables. Choose **Dark** or **Light**, then **Export font card** to save a 1600 × 900 Font Spec Card PNG.
- Before you initialize a library, you can inspect a color with `pour color`, sample a local image with `pour sample` or read font metadata with `pour font FILE.ttf`. Add `--out font.png` to save the card. Use `pour contrast` to grade foreground and background pairs in a WCAG contrast matrix.
- Export a library-wide palette or color vision deficiency (CVD) simulation from Rune’s Taste view. Use `pour palette --all [--cvd] [--out FILE.png]` to combine colors from all local regular boards, including private boards. Add `--cvd` for Machado color vision simulations and `--out` for a 1600 × 900 PNG.
- Import CSS custom properties or W3C Design Tokens Community Group (DTCG) JSON as a style guide with `pour import --css` or `pour import --tokens`. Export either format with `pour export --tokens css` or `pour export --tokens dtcg`.
- Present a board offline from Rune’s **Share / Export** drawer. Choose **Slideshow HTML** or run `pour export studio --slideshow studio.html`. The [interactive HTML slideshow](docs/self-hosting.md#offline-html-slideshow) embeds previews, blocks network requests and supports keyboard navigation, a grid overview and fullscreen.
- Export a board as a Figma-editable vector layout with embedded image previews using `pour export --svg`. Use `pour export --pdf` for a pure-Blood multi-page PDF lookbook, `pour export --single-file` for self-contained HTML with zero network requests, or `pour deck` for a multi-slide PNG carousel.
- Recover deleted boards and items, compare board snapshots and verify or restore private `.pourbackup` archives. Follow public nodes, mirror verified originals for offline use and repour references with attribution.
- Connect a coding agent through the [72-tool stdio MCP server](docs/cli.md#mcp-tools). Use `export_slideshow` to generate the same HTML from an agent. The [23 bundled Psychoscript recipes](docs/recipes.md) include `shadcn-theme.js`, `figma-variables.js` and `brand-kit-md.js`.

The v1.12 [offscreen Rune benchmark](docs/benchmarks.md#offscreen-rune-run) measured **0.687 ms p50 / 1.203 ms p95** while panning a Wall of 4,096 saves over 120 frames. The workload used one real preview and 4,095 synthetic entries.

## Chromium Clipper v1.0

- Capture a region or a full-page screenshot. Use **Harvest page** to select images or inline SVGs. Highlight text before opening the popup, then press **Cmd+Enter** or **Ctrl+Enter** in the quote card to save it.
- Hover over or focus a swatch to see its WCAG contrast against Paper and Obsidian. Choose **Copy CSS** in the **Style guide** preview, save the variables as `theme.css`, then run `pour import --css theme.css --board studio` to import them into a board.
- Use **Filter boards** when the picker has six or more boards. **Clipped earlier** flags a page already saved to the selected board. The **Recent** log shows the last eight clips and whether they were saved or queued.

See the [Clipper setup and shortcuts](docs/clipper.md). The extension in this checkout reports version `0.1.0` in Chromium.

## Quickstart

Install the CLI on Apple silicon macOS or on x86-64 or ARM64 Linux.

```sh
curl -fsSL https://pour.sh/install | sh
export PATH="$HOME/.local/bin:$PATH"
```

Use a local image for `reference.png`.

```sh
pour init
pour board create studio --title "Studio references"
pour save ./reference.png --board studio --tags typography
pour board show studio --json
pour search --color '#dc1f3a' --json
pour search --tag typography --save-smart type-studies --json
pour export --svg studio --out studio.svg
pour export studio --slideshow studio.html
```

The library defaults to `~/.pour`. Set `POUR_HOME` to use another directory. With the desktop app installed, run `pour window show`. Use `pour describe --json` for the CLI contract or run `pour mcp` from a trusted MCP client.

## Build and verify

From a checkout, install [Blood 0.0.21](https://github.com/anomalyco/blood) and Clang 16 or newer. The first build fetches pinned Blood packages. Run the core build, then put `build/pour` on your path if you want to use that build for the quickstart.

```sh
POUR_JOBS=4 ./tools/check --core
export PATH="$PWD/build:$PATH"
```

With Node.js 22 or newer, check the scripts and all nine served web assets. The demo uses the built CLI, Python 3, `jq`, `curl` and Chrome or Chromium to exercise disposable libraries, a local registry and creator nodes.

```sh
/bin/bash tools/check --scripts
/bin/bash tools/demo-network
```

See the [Pour manual](docs/README.md) for workflows, deployment and the CLI reference. [Contributing](CONTRIBUTING.md) covers the Rune toolchain and desktop verification. [MIT license](LICENSE).
