# Pour architecture

The Blood engine owns library writes, indexing and peer sync. The CLI, stdio MCP server and HTTP handlers call that engine directly. The native Rune GPU app uses the same engine through a private Unix socket. Public visitors read selected boards from a creator node or its static export.

```mermaid
flowchart LR
    CLI["CLI and stdio MCP"] --> Engine["Blood engine"]
    App["Rune desktop app"] -->|Unix socket| Daemon["Blood daemon"]
    Daemon --> Engine
    Extension["Chromium MV3 Clipper"] -->|Loopback HTTP| Clipper["Clipper API"]
    Clipper --> Engine
    Engine --> Core["Pure Blood core"]
    Engine --> Store["Library files and SQLite index"]
    Engine --> VM["Psychoscript VM"]
    Engine --> Node["Live node or static export"]
    Viewer["Web viewer"] -->|Boards and media| Node
    Viewer -->|Handle lookup and discovery| Registry["pour.sh registry"]
    Registry -->|Verify and index public metadata| Node
```

## Source map

### Blood core

All modules live in [`core/`](../core/). The core package has no external dependencies or filesystem, network, clock or process access.

| Modules | Responsibility |
| --- | --- |
| `lib.blood`, `vision.blood`, `search.blood` | Library and protocol types, SHA-256 content addresses, OkLab swatches, dHash and ranked search. |
| `audit.blood`, `contrast.blood`, `cvd.blood` | Board audits, WCAG contrast matrices and Machado simulation for protanopia, deuteranopia and tritanopia. |
| `cluster.blood`, `diff.blood`, `harmony.blood` | Visual and palette clustering, board and palette comparisons, and OkLCh harmonies. |
| `exif.blood`, `font.blood`, `pdf.blood` | Image metadata parsing and JPEG metadata stripping, SFNT font inspection, and the PDF page and file writer. |
| `compiler.blood`, `export.blood`, `package.blood` | Design briefs and tokens, token serialization, and the package declaration. |

### Blood engine

All modules live in [`engine/`](../engine/). The engine connects the core to disk, SQLite, processes and the network.

| Modules | Responsibility |
| --- | --- |
| `lib.blood`, `package.blood`, `library.blood`, `index.blood`, `domain.blood` | Shared argument and error handling, package dependencies, board and flow operations, SQLite indexing and hostname validation. |
| `media.blood`, `import.blood`, `bookmarks.blood`, `capture.blood`, `watch.blood`, `clipper.blood` | Original and preview storage, batch imports, bookmark parsing, browser capture, folder watching and loopback Clipper requests. |
| `curation.blood`, `smart.blood`, `dedupe.blood`, `stats.blood`, `contrast.blood` | Tags, sections and clustering, smart board queries, duplicate grouping, taste analytics and contrast reports. |
| `backup.blood`, `bundle.blood`, `merge.blood`, `doctor.blood`, `history.blood`, `inventory.blood`, `snapshot.blood` | Verified library backup and recovery, board bundles and merges, library repair, activity, trash and snapshots. |
| `sheet.blood`, `og.blood`, `lettering.blood`, `export_html.blood`, `export_md.blood`, `export_pdf.blood` | PNG sheets, storyboards, posters and social cards, shared raster lettering, offline HTML, Markdown vaults and PDF lookbooks. |
| `node.blood`, `peer.blood`, `feed.blood`, `registry.blood`, `auth.blood`, `limits.blood` | Node routes and static export, following and mirroring, repour and Starter Packs, Atom, handle discovery, authentication and rate limits. |
| `daemon.blood`, `window.blood`, `pack.blood` | Unix socket dispatch, Rune window controls, design packs and confined recipe execution. |

The rasterizer, PDF writer, SFNT parser, OkLab math and dHash run in Blood with no external renderer, font parser or subprocess. The engine uses Blood image and SVG packages for supported previews and PNG encoding. PDF export lays out saved previews, text and flow steps into raster pages and writes a PDF directly. Font inspection reads SFNT tables from TrueType and OpenType files. Generating an ingested font specimen preview is a separate operation that uses ImageMagick. Video previews use FFmpeg. Headless webpage capture and production Clerk verification use the optional Node.js adapters under [`engine/`](../engine/).

### Clients and assets

| Path | Responsibility |
| --- | --- |
| [`cli/`](../cli/) | `main.blood` handles entry and exit status, `describe.blood` exposes the CLI contract, `skill.blood` emits the bundled guide, `mcp.blood` handles stdio JSON-RPC and `tools.blood` defines and dispatches the 61 MCP tools. `package.blood` declares the package. |
| [`app/src/`](../app/src/) | `main.rs` wires the Rune app, `library.rs` handles library data and socket requests, and `commands.rs` implements the command palette. `brand.rs`, `view.rs`, `art.rs` and `demo.rs` supply theme, UI elements and demo content. |
| Rune browsing and curation | `gallery.rs`, `spatial.rs`, `board.rs`, `flows.rs`, `screens.rs`, `phone.rs`, `search.rs`, `curate.rs`, `smart.rs` and `taxonomy.rs`. |
| Rune analysis and export | `palette.rs`, `palette/harmony.rs`, `audit.rs`, `audit/demo.rs`, `compare.rs`, `diff.rs`, `cluster.rs`, `duplicates.rs`, `taste.rs`, `studio.rs`, `share.rs`, `share/html.rs` and `portfolio.rs`. |
| Rune library and network views | `activity.rs`, `health.rs`, `trash.rs`, `snapshots.rs`, `profile.rs`, `peers.rs` and `starter.rs`. |
| [`web/`](../web/) | The nine served assets are `mark.svg`, `styles/pour.css`, `pour.js` and the HTML and JavaScript pairs for `node`, `claim` and `discover`. Live nodes and static exports share viewer assets. |
| [`clipper/`](../clipper/) | Chromium Manifest V3 extension. `background.js` handles browser actions and the local queue, `content.js` and `styleguide.js` inspect the page, and `popup.html`, `popup.css` and `popup.js` provide capture controls. |
| [`recipes/`](../recipes/) and [`vendor/psychoscript/`](../vendor/psychoscript/) | Seventeen shipped scripts and the vendored JavaScript compiler and runtime. Recipes get board data and tokens. They have no filesystem, network, clock, randomness or host functions, and execution and output are bounded. |
| [`site/`](../site/) and [`deploy/`](../deploy/) | Static product site and public docs, plus deployment templates and installer for creator nodes and the registry. |

## Library layout

```text
$POUR_HOME/                          Defaults to ~/.pour
  pour.json                         Profile and node configuration
  boards/<slug>/board.json          Source of truth for board data, items and flows
  boards/<slug>/flows/<flow>.json   Per-flow records
  boards/<slug>/styleguide.json     Style guide records
  boards/<slug>/design.md           Optional published design brief
  boards/<slug>/snapshots/          Named board snapshots
  blobs/<prefix>/<sha256>.<ext>     Content-addressed originals
  thumbs/<sha256>_400.png           Preview, with a separate 960px variant
  index.sqlite                      Rebuildable index
  history.ndjson                    Recent library activity
  following/<handle>/               Peer manifest, boards, previews and optional mirrored originals
  trash/board-<slug>/               Restorable boards
  trash/items/<slug>/<id>.json      Restorable item records
  run/                              Daemon and window sockets, locks and runtime state
```

Saves with identical bytes share an original. Use `pour reindex` to rebuild SQLite from board files. Board and item deletion moves records into reversible trash. Permanent purge requires `--yes`. A verified `.pourbackup` carries live boards, referenced originals, history and snapshots. Restore rebuilds previews and the index in a fresh library.

## Local interfaces and locks

The daemon listens at `$POUR_HOME/run/pour.sock` with mode `0600`. Clients open one connection per newline-terminated JSON request and receive one JSON reply. The app uses a separate Rune inspector at `$POUR_HOME/run/window.sock`. Use `pour shot` for offscreen PNG and text-tree capture or `pour window` to drive the live app by stable control key. See the [CLI reference](cli.md#daemon-socket-protocol).

The engine normally takes a nonblocking shared `flock` on `$POUR_HOME/.lock` for reads and dry runs, and an exclusive lock for library writes. Independent readers can proceed together. Board writes and corresponding index updates run under the writer lock. The daemon also holds `run/daemon.lock` for its lifetime.

Live public HTTP GET handlers read published data without taking the library lock. Headless capture and peer sync fetch over HTTP outside the library lock, then acquire it for writes. Peer sync has a separate `run/follow.lock` to serialize sync jobs. It validates media in a staging directory before swapping the cache under the exclusive library lock. Registry verification also fetches without holding its per-handle lock, then rechecks the reservation under that lock before saving changes.

## Network and privacy boundaries

- Creator nodes and static exports expose only public boards and the originals they reference. Private and unlisted boards stay local. If a public board references a blob, that blob is public even if a private board also uses it. A follow caches manifests and previews, `--mirror` caches verified originals, and a repour copies content with attribution.
- The registry stores account and discovery metadata, verifies control through a challenge in the node manifest and points visitors to creator-hosted media.
- Successful live GETs for public data and media use wildcard CORS without credentials. Clipper `/api/*` routes are loopback-only, check Host and origin, and require the token in `$POUR_HOME/clipper.token` for reads and writes. The public creator proxy returns 404 for these routes.
- Indexed EXIF fields exclude GPS. Original images can retain embedded metadata. Static export with `--strip-exif` clears camera fields, strips JPEG APP1 and APP13 segments from exported copies and rehashes those copies.
- Local saves, search, curation, cached boards and poster rendering work offline. Refreshing a peer, capturing a URL and claiming a handle contact the network.

See the [protocol](protocol.md), [security guide](security.md) and [self-hosting playbook](self-hosting.md) for the public contracts and deployment checks.
