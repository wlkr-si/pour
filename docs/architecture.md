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

Module paths in each table are relative to the directory named above it.

### Blood core

The pure Blood modules in [`core/`](../core/) work without filesystem, network, clock or process access.

| Modules | Responsibility |
| --- | --- |
| `lib.blood`, `vision.blood`, `search.blood` | Library and protocol types, content addresses, OkLab swatches, dHash and ranked search. |
| [`color.blood`](../core/color.blood), [`css_color.blood`](../core/css_color.blood), `harmony.blood` | Standalone color reports, shared CSS color parsing and OkLCh harmonies. |
| `audit.blood`, `contrast.blood`, `cvd.blood` | Board audits, WCAG contrast matrices and Machado simulation for protanopia, deuteranopia and tritanopia. |
| [`theme.blood`](../core/theme.blood) | Derives 11 semantic tokens per mode from board swatches. Light and Dark each report six text and background pairs with at least 4.5:1 contrast (WCAG AA). |
| `cluster.blood`, `diff.blood` | Visual and palette clustering and board comparisons. |
| [`css.blood`](../core/css.blood), [`dtcg.blood`](../core/dtcg.blood), `export.blood` | CSS and W3C DTCG style guide imports and design-token serialization. |
| `exif.blood`, `font.blood`, `pdf.blood` | Image metadata and JPEG metadata stripping, SFNT font inspection including the `monospace` flag from OpenType `post.isFixedPitch` and PDF writing. |
| `compiler.blood`, `package.blood` | Design briefs and tokens, and the package declaration. |

### Blood engine

The modules in [`engine/`](../engine/) connect the core to disk, SQLite, processes and the network.

| Modules | Responsibility |
| --- | --- |
| `lib.blood`, `package.blood`, `library.blood`, `domain.blood` | Shared arguments and errors, package dependencies, library commands and hostname validation. |
| `index.blood`, `smart.blood`, [`facets.blood`](../engine/facets.blood) | SQLite indexing, ranked search, private live smart boards and filter counts. |
| `media.blood`, [`sample.blood`](../engine/sample.blood), `import.blood`, `bookmarks.blood` | Original and preview storage, standalone image sampling, batch imports and bookmark parsing. |
| `capture.blood`, `capture.mjs`, `watch.blood`, `clipper.blood` | Browser capture and its optional Node.js adapter, folder watching and the loopback Clipper API. |
| `curation.blood`, `dedupe.blood`, `stats.blood`, `contrast.blood`, [`palette_diff.blood`](../engine/palette_diff.blood) | Tags, sections and clustering, duplicate grouping, taste analytics, board contrast reports and palette comparisons. |
| [`digest.blood`](../engine/digest.blood), [`digest_card.blood`](../engine/digest_card.blood) | Recent library activity summaries and PNG digest cards. |
| [`font.blood`](../engine/font.blood) | Standalone SFNT font reads and 1600 × 900 Font Spec Cards, available without a library. |
| [`theme.blood`](../engine/theme.blood) | Reads a regular or smart board for `pour theme` and renders the optional 1600 × 900 UI Theme Specimen Card PNG in pure Blood. Both modes appear on the card. |
| `sheet.blood`, `og.blood`, `lettering.blood` | PNG contact sheets, storyboards, library-wide palette specimens and color vision cards, social cards and shared raster lettering. |
| [`deck.blood`](../engine/deck.blood), [`deck_output.blood`](../engine/deck_output.blood) | Carousel slide layout and rendering, staged PNG output and replacement checks. |
| `export_html.blood`, `export_md.blood`, `export_pdf.blood`, [`export_svg.blood`](../engine/export_svg.blood) | Self-contained HTML, Markdown vaults, multi-page PDF lookbooks and Figma-editable SVG board layouts. |
| [`export_slideshow.blood`](../engine/export_slideshow.blood) | Builds a single offline HTML presentation with embedded previews, inline controls and a pure CSS scroll-snap fallback. |
| `backup.blood`, `bundle.blood`, `merge.blood`, `doctor.blood` | Verified backups and recovery, portable board bundles, library merges and repair. |
| `history.blood`, `inventory.blood`, `snapshot.blood` | Recorded activity, trash and library inventory, and board snapshots. |
| `node.blood`, `peer.blood`, `feed.blood` | Live nodes and static exports, following and mirroring, repours and Starter Packs, and Atom feeds. |
| `public_flows.blood`, `references.blood` | List public flows, check revisions and import browser Saved JSON into private boards. |
| `registry.blood`, `discovery.blood`, `auth.blood`, `limits.blood`, `clerk/verify.mjs` | Verified handles, board listings and public save search, authentication, rate limits and the production Clerk adapter. |
| `daemon.blood`, `window.blood`, `pack.blood` | Unix socket dispatch, Rune window controls, design packs and confined recipe execution. |

PDF export renders saved previews, text and flow steps to pages and writes the PDF in Blood. SVG export writes editable text and vector shapes with embedded PNG previews. The rasterizer, SFNT parser, OkLab math and dHash also run in Blood. The engine uses Blood image and SVG packages for previews and PNG encoding. For standalone font inspection, the engine reads the local file and passes its bytes to the core SFNT parser. The engine renders the optional metadata card with shared raster lettering. Ingested font specimens use ImageMagick for preview generation, and video previews use FFmpeg.

### Clients and assets

| Path | Responsibility |
| --- | --- |
| [`cli/`](../cli/) | `main.blood` handles entry and exit status, `describe.blood` exposes the CLI contract, `skill.blood` emits the bundled guide, `mcp.blood` handles stdio JSON-RPC and `tools.blood` defines and dispatches the [MCP tools](cli.md#mcp-tools), including `discover_public` for public saves, `board_theme` for semantic tokens and specimen cards, `export_slideshow` for offline HTML, `inspect_font` for metadata and optional PNG cards and `library_palette` for colors across all local regular boards. `package.blood` declares the package. |
| [`app/src/`](../app/src/) | `main.rs` wires the Rune app, `library.rs` handles library data and socket requests, and `commands.rs` implements the command palette. `brand.rs`, `view.rs`, `art.rs` and `demo.rs` supply the theme, UI elements and demo content. |
| Rune browsing and curation in `app/src/` | `gallery.rs`, `spatial.rs`, `board.rs`, `flows.rs`, `screens.rs`, `phone.rs`, `search.rs`, `curate.rs`, `smart.rs` and `taxonomy.rs`. |
| Rune flow review in `app/src/` | `curate/intake.rs` reviews local file batches. `discovery/flows.rs` reviews public sequences before saving them privately. |
| [`app/src/sample.rs`](../app/src/sample.rs) | **Cmd+K → Sample image** opens the Image Sampler Studio for local previews, swatches and palette copying. |
| [`app/src/palette/theme.rs`](../app/src/palette/theme.rs) | **Palette → UI theme** and **Cmd+K → UI theme** open the UI Theme Studio. Rune validates the token values and contrast checks before showing the previews. |
| [`app/src/font.rs`](../app/src/font.rs) | Rune’s Font Inspector Studio shows the font’s weight on a 100–900 ruler, lists OpenType table tags and exports a 1600 × 900 Font Spec Card PNG in Dark or Light. |
| Rune inspection and comparison in `app/src/` | [`color.rs`](../app/src/color.rs), `palette.rs`, `palette/cards.rs`, `palette/contrast.rs`, `palette/harmony.rs`, `palette/vision.rs`, `audit.rs`, `audit/demo.rs`, `compare.rs`, `diff.rs`, `cluster.rs` and `duplicates.rs`. |
| Rune taste and export in `app/src/` | `taste.rs`, [`taste/facets.rs`](../app/src/taste/facets.rs) and [`digest.rs`](../app/src/digest.rs) cover analytics, search facets and recent activity. [`share.rs`](../app/src/share.rs) builds the Share / Export drawer. [`share/document.rs`](../app/src/share/document.rs) handles document exports, including Slideshow HTML. `studio.rs` and `portfolio.rs` handle studio views and portfolio exports. |
| Rune library and network views in `app/src/` | `activity.rs`, `health.rs`, `trash.rs`, `snapshots.rs`, `profile.rs`, `peers.rs`, `starter.rs` and `discovery.rs`. |
| [`update/`](../update/), [`update.blood`](../engine/update.blood) and [`update.rs`](../app/src/update.rs) | The signed Mac updater, its `pour update` command, and the version control, menu item and Updates drawer in Rune. |
| [`web/`](../web/) | The creator node renders `node.html` for live and static board pages. Both ship with `mark.svg`, `styles/pour.css`, `styles/fonts.css`, `pour.js` and `node.js`. The registry serves the claim and discovery HTML and scripts with the shared styles, mark and `pour.js`. |
| [`clipper/`](../clipper/) | Chromium Clipper v1.1 (Manifest V3). `background.js` handles browser actions and the local queue, `content.js` and `styleguide.js` inspect the page, and `popup.html`, `popup.css` and `popup.js` provide capture controls. The popup shows live H1, H2, Body and Mono families, sizes and weights when available, with **Copy DTCG JSON** beside **Copy CSS**. |
| [`recipes/`](../recipes/) and [`vendor/psychoscript/`](../vendor/psychoscript/) | 23 bundled Psychoscript recipes (including `shadcn-theme.js`, `figma-variables.js` and `brand-kit-md.js`) and the vendored JavaScript compiler and runtime. Recipes receive board data and tokens. Execution and output are bounded, and scripts have no filesystem, network, clock, randomness or host functions. |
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

Rune sends `{"args":["theme","studio"]}` to derive the same Light and Dark tokens as `pour theme studio --json` and MCP’s `board_theme`. Adding `--out` and a PNG path renders both modes. The [50-save benchmark](benchmarks.md) measured about **21.8 ms median** per card.

The daemon accepts `export BOARD --slideshow FILE.html`, `font` and `sample`. These requests reach the same engine functions as the CLI and the MCP tools `export_slideshow`, `inspect_font` and `sample_image`. Rune’s **Inspect font** command sends `font` with the local path and adds `--out` and `--theme` for card export. **Share / Export** → **Slideshow HTML** sends `export` with `--slideshow` to write a single [offline presentation](self-hosting.md#offline-html-slideshow).

Rune’s [Pinboard](../app/src/screens.rs) displays live X/Y coordinates. Arrow keys move a selected pin 16 px, or 64 px with Shift. With **Snap 24px** enabled, those steps become 24 and 72 px. **Fit** (`0`) changes the view and **Reset layout** rearranges the pins. The [Taste view](../app/src/taste.rs) requests `palette --all` and adds `--cvd` for color vision simulations. Both exports include private regular boards.

The [v1.12 offscreen Rune run](benchmarks.md#offscreen-rune-run) measured **0.687 ms p50 / 1.203 ms p95** over 120 frames while panning the Wall with 4,096 saves (one real preview and 4,095 synthetic entries).

The engine normally takes a nonblocking shared `flock` on `$POUR_HOME/.lock` for reads and dry runs, and an exclusive lock for library writes. Independent readers can proceed together. Board writes and corresponding index updates run under the writer lock. The daemon also holds `run/daemon.lock` for its lifetime.

Live public HTTP GET handlers read published data without taking the library lock. Headless capture and peer sync fetch over HTTP outside the library lock, then acquire it for writes. Peer sync has a separate `run/follow.lock` to serialize sync jobs. It validates media in a staging directory before swapping the cache under the exclusive library lock. Registry verification also fetches without holding its per-handle lock, then rechecks the reservation under that lock before saving changes.

## Network and privacy boundaries

- Creator nodes and static exports expose only public boards and the originals they reference. Private and unlisted boards stay local. If a public board references a blob, that blob is public even if a private board also uses it. A follow caches manifests and previews, `--mirror` caches verified originals, and a repour copies content with attribution.
- The registry verifies control through a manifest challenge. Verification and refresh write board listings and a bounded public-save search projection to the handle record. Existing records without the projection still serve board listings. Discover, Rune, `pour discover --items` and MCP `discover_public` use the registry for item search. Creators serve the originals and PNG thumbnails from their nodes.
- Live gallery previews derive from the library's 400px PNGs. Static export writes smaller JPEG variants when available and ships the PNGs for compatibility and digest checks.
- Successful live GETs for public data and media use wildcard CORS without credentials. Clipper `/api/*` routes are loopback-only, check Host and origin, and require the token in `$POUR_HOME/clipper.token` for reads and writes. The public creator proxy returns 404 for these routes.
- Indexed EXIF fields exclude GPS. Original images can retain embedded metadata. Static export with `--strip-exif` clears camera fields, strips JPEG APP1 and APP13 segments from exported copies and rehashes those copies.
- Local saves, search, curation, cached boards and poster rendering work offline. Public item search, refreshing a peer, capturing a URL and claiming a handle contact the network.

See the [protocol](protocol.md), [security guide](security.md) and [self-hosting playbook](self-hosting.md) for the public contracts and deployment checks.
