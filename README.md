# Pour

Pour is a local-first visual reference library for screenshots, artwork, UI flows and style guides. The Blood engine stores your library in plain folders with a rebuildable SQLite index. Use the native Rune GPU desktop app, the CLI or a coding agent without creating an account.

Publish selected boards through the decentralized [Open Pour Protocol](docs/protocol.md). Your live or static node serves its own media. The registry at [pour.sh](https://pour.sh) resolves `pour.sh/@handle` profiles to creator nodes and indexes public boards for discovery.

## What you can do

- Arrange references on a spatial canvas, browse them in a masonry wall and compare screens in ordered, Mobbin-style flows with captions and interaction notes.
- Save images, selected quotes, screenshots and computed styles with the Chromium Manifest V3 [Clipper](docs/clipper.md). The Clipper v0.9 update adds recent clip activity, WCAG swatch contrast badges and keyboard submission.
- Search by OkLab color and visual similarity, build OkLCh harmonies, simulate color vision deficiencies with Machado matrices and grade foreground and background pairs in a WCAG contrast matrix. Inspect TrueType and OpenType font metadata with the Blood parser.
- Render PNG contact sheets, storyboards and Creator Portfolio Posters, and print PDF lookbooks using Blood. Export a board as one offline HTML file with embedded previews, notes and flows.
- Recover deleted boards and items in the desktop Trash Studio, compare board snapshots and create, verify or restore a private `.pourbackup`.
- Follow a node by URL or handle, mirror verified originals for offline use and share lists of peers as Starter Packs. Repour public references into your library with attribution.
- Give a coding agent access through the [61-tool stdio MCP server](docs/cli.md#mcp-tools), or run one of the [17 confined Psychoscript recipes](docs/recipes.md) to turn a board into tokens, an accessibility report or another export.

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
```

The library defaults to `~/.pour`. Set `POUR_HOME` to use another directory. With the desktop app installed, run `pour window show`. Use `pour describe --json` for the CLI contract or run `pour mcp` from a trusted MCP client.

## Build and verify

From a checkout, install [Blood 0.0.21](https://github.com/anomalyco/blood) and Clang 16 or newer. The first build fetches pinned Blood packages. Run the core build, then put `build/pour` on your path if you want to use that build for the quickstart.

```sh
POUR_JOBS=4 ./tools/check --core
export PATH="$PWD/build:$PATH"
```

With Node.js 22 or newer, check the scripts and served web assets. The demo uses the built CLI, Python 3, `jq`, `curl` and Chrome or Chromium to exercise disposable libraries, a local registry and creator nodes.

```sh
/bin/bash tools/check --scripts
/bin/bash tools/demo-network
```

See the [Pour manual](docs/README.md) for workflows, deployment and the CLI reference. [Contributing](CONTRIBUTING.md) covers the Rune toolchain and desktop verification. [MIT license](LICENSE).
