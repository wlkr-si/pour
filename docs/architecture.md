# Pour architecture

Pour is a local-first visual library. The Blood engine owns library writes and indexing. The desktop app, CLI, MCP server and HTTP handlers use the same engine. Publishing exposes selected boards through a read-only node protocol.

```mermaid
flowchart LR
    CLI["Blood CLI and stdio MCP"] --> Engine["Blood engine"]
    App["Native Rune GPU app"] -->|Private Unix socket| Daemon["Blood daemon"]
    Daemon --> Engine
    Extension["Chromium MV3 clipper"] -->|Loopback HTTP| Clipper["Blood clipper API"]
    Clipper --> Engine
    Engine --> Core["Pure Blood core"]
    Engine --> Store["Local library and SQLite index"]
    Engine --> VM["Vendored Psychoscript VM"]
    Engine --> Node["Creator node or static export"]
    Viewer["Web viewer"] -->|Board JSON and media| Node
    Viewer -->|Discover and resolve handles| Registry["pour.sh registry"]
    Registry -->|Verify ownership and index public metadata| Node
```

## Source map

| Path | Responsibility |
| --- | --- |
| [`core/`](../core/) | Library and protocol types, palette and visual similarity math, ranked text search, EXIF parsing and JPEG metadata removal. No filesystem, network, clock or process effects. |
| [`engine/`](../engine/) | Ingest, imports, board mutations, SQLite indexing, poster rendering, daemon and HTTP listeners, node sync and registry state. |
| [`cli/`](../cli/) | Command dispatch, JSON replies and exit codes, command descriptions and stdio MCP. |
| [`app/`](../app/) | Native Rust and Rune GPU views. Sends library requests over the daemon socket. Rune's inspector handles window automation and offscreen screenshots. |
| [`web/`](../web/) | HTML, CSS and JavaScript assets for the node viewer, handle claims and discovery. Dynamic nodes and static exports share viewer assets. |
| [`clipper/`](../clipper/) | Chromium Manifest V3 extension for image and screenshot capture, recording flows and collecting page styles. |
| [`site/`](../site/) | Static product site and public docs. Its claim page directs readers to a running registry. |
| [`vendor/psychoscript/`](../vendor/psychoscript/) | Vendored JavaScript compiler and runtime used for local recipes. |

## Library layout

```text
$POUR_HOME/                          Defaults to ~/.pour
  pour.json                         Local profile and node configuration
  boards/<slug>/board.json          Board data, including items and flows
  boards/<slug>/flows/<flow>.json   Per-flow records
  boards/<slug>/styleguide.json     Style guide records
  boards/<slug>/design.md           Optional design brief
  blobs/<prefix>/<sha256>.<ext>     Content-addressed originals
  thumbs/<sha256>_400.png           Generated previews, also available at 960px
  index.sqlite                      Rebuildable index of boards and items
  following/<handle>/               Cached peer manifests, boards and previews
  trash/board-<slug>/               Restorable boards
  trash/items/<slug>/<id>.json      Restorable item records
  run/                              Daemon and window sockets and runtime state
```

The engine persists board files and updates the SQLite index. `pour reindex` rebuilds the index from the board files. Saves with identical bytes share a blob. Deleting a board or item moves it into reversible trash. Permanent purge requires `--yes`. [Board writes and indexing](../engine/index.blood) · [Trash inventory](../engine/inventory.blood)

## Network and privacy boundaries

- **Creator nodes own the media.** `pour serve` and `pour export --static` expose the public board set through `/.well-known/pour.json`, `/boards/<slug>/board.json`, `/blobs/<hash>` and `/thumbs/<hash>`. A follow caches manifests and previews. A repour copies the media into the recipient's library and preserves attribution. [Node server](../engine/node.blood) · [Peer client](../engine/peer.blood)
- **The registry stores metadata.** The `pour.sh` deployment routes to `pour registry serve`. It resolves handles to verified origins and indexes public listings with thumbnail URLs pointing to creator nodes. Ownership is checked against a challenge in the node manifest. [Registry engine](../engine/registry.blood) · [Deployment routing](../deploy/Caddyfile)
- **Clipper writes are loopback-only.** The local HTTP listener checks the request's host and origin. Clipper calls require the bearer token in `$POUR_HOME/clipper.token` (mode `0600`). The public node listener serves read-only routes. [Clipper handler](../engine/clipper.blood)
- **Indexed EXIF fields exclude GPS.** Originals retain embedded metadata. `pour export --static DIR --strip-exif` omits camera metadata from exported board JSON, removes JPEG APP1 and APP13 segments and rehashes the exported JPEGs. [EXIF parser](../core/exif.blood) · [Static export](../engine/node.blood)
- **Recipes run in a confined VM.** A recipe gets board data and tokens. It receives no host functions, filesystem, network, clock or randomness. The engine limits time, steps, heap and output. [Recipe runner](../engine/pack.blood)
- **Local operation requires zero network.** Local file saves, board curation, search, bundled Are.na and Markdown imports, cached follows and poster rendering work without a registry or an internet connection. URL capture, peer refresh and handle claims make explicit network requests. [Import engine](../engine/import.blood) · [Self-hosting guide](self-hosting.md)

Use `pour describe --json` to inspect the CLI contract and [`tools/demo-network`](../tools/demo-network) to exercise the local library and a pair of disposable loopback nodes.
