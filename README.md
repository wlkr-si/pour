# Pour

A local visual library for screenshots, artwork, multi-screen flows and style guides. Pour keeps files in plain folders, extracts five OkLab swatches, and finds related images by color and a 64-bit difference hash. No account is required.

Early alpha. The [product spec](docs/spec.md) describes the roadmap. The commands below are available now.

## Start a library

Install [Blood 0.0.21](https://github.com/anomalyco/blood) and Clang 16 or newer. The first build fetches pinned Blood packages. The CLI has been exercised on Apple silicon.

```sh
POUR_JOBS=4 ./tools/check --core
export PATH="$PWD/build:$PATH"
export POUR_HOME="$HOME/.pour"
pour init
pour board create studio --title "Studio references" --tags typography,print
pour save poster.png --board studio --tags print --title "Summer exhibition"
pour search --color '#dc1f3a' --kind save --json
pour status --json
```

Use the ID from a save or a search result for the next commands.

```sh
pour similar "$ID"
pour annotate studio "$ID" "Wide gutters separate the type from the image."
pour flow create studio signup --title "First visit" --app "Studio"
pour flow add-step studio signup "$ID" --screen-name Welcome --caption "Opening screen" --interaction "Tap Start"
pour flow show studio signup
pour flow sheet studio signup --out signup.png --theme dark --cols 5
pour styleguide tokens.json --board studio
pour styleguide sheet studio --out guide.png --theme light
pour search --kind flow
pour search poster --tag print
pour note "Look twice." --author Studio --board studio --section Ideas
pour board cover studio "$ID"
pour search --kind note --section Ideas
pour search --mood warm --sort hue
pour search --color '#dc1f3a,#f7f5f2' --sort recent
pour board list
pour board show studio
```

Use `--section` on saves and notes. A note keeps the full text and author alongside its typeset SVG preview. Long previews are shortened. The cover leads the board's share image and discovery thumbnails. Color search requires a swatch within 0.14 OkLab units of each requested color and ranks by mean distance. The lead swatch determines mood (warm, cool, dark, light, vivid or muted) and hue or lightness order. Recent puts the newest saves first.

Captions are searchable and appear in `pour pack` design briefs. They are public on published boards. Use up to 2048 bytes or clear one with `pour annotate studio "$ID" --clear`.

A style guide is a JSON object with string arrays. Colors use six-digit hex.

```json
{"colors":["#dc1f3a"],"fonts":["Inter"],"type_scale":["16px"],"radii":["8px"],"spacing":["12px"]}
```

PNG, JPEG, GIF, WebP and SVG use Blood decoders. SVG support is limited to the shapes and styles understood by Blood. Animated files use the first frame. HTTP and HTTPS saves require curl. HTML saves keep the original page and use a generic card for the preview. MP4 and WebM previews require FFmpeg. TTF and OTF specimens require ImageMagick. Use trusted files and URLs.

## Import a folder or page

```sh
pour watch ./drop --board studio --tags reference --timeout 60
pour watch ./drop --board studio --once
pour clip-url https://example.org --board studio --styleguide --flow homepage
```

Watch polls the chosen folder every 200 ms, skipping links, hidden files and subdirectories. Normal mode picks up new or changed files after their size and modification time settle. It runs until interrupted or the timeout in seconds expires. Use `--once` to import current files in one pass. Each line is a JSON event. Duplicate content keeps its original metadata.

`clip-url` and MCP `clip_url` take a 1440 × 960 viewport screenshot in a fresh headless Chromium profile. Add `--styleguide` for computed colors, fonts, sizes, radii and spacing. `--flow` creates or appends a step. Dry runs still load the page. Install Node 22+ and Chromium, or set `POUR_CHROMIUM` to the browser executable. Keep `engine/capture.mjs` with the binary tree or set `POUR_CAPTURE_ADAPTER` to its path. Capture accepts public HTTP(S) pages on standard ports over IPv4, or an explicit localhost or 127.0.0.1 page for local development. Local pages load same-origin resources only. Requests are limited to 128 GETs and 32 MB total. Pages requiring login, interaction or slow scripts may be incomplete.

## Migrate a collection and export tokens

```sh
pour import ./archive --from folder --board studio --dry-run
pour import ./References.library --from eagle --board studio
pour import ./bookmarks.html --from bookmarks --board studio
pour export --tokens css studio
pour export --tokens tailwind studio --out theme.css
pour export --tokens dtcg studio --out tokens.json
pour export --tokens swiftui studio --out Palette.swift
pour export --tokens rune studio --out palette.rs
```

Choose an existing board. Folder import walks nonhidden folders, skips links and reads PNG, JPEG, GIF, WebP, SVG and MP4. Relative paths become sections and folder names become tags. Eagle import resolves the first assigned folder to a section, adds folder names to tags and keeps annotations and HTTP(S) sources. Browser HTML imports HTTP(S) bookmarks as notes with folder tags. No links are fetched. Repeating an import keeps existing metadata. Each batch accepts up to 50,000 items at 128 MB per file.

Exports use the board's ranked swatches followed by additional captured colors. SwiftUI uses sRGB and Rune uses linear components. CSS, Tailwind v4 and DTCG also include style guide tokens. CSS omits unsupported values. DTCG keeps compound lengths as strings. Without `--out`, pipe the output directly or use `--json` for a result object. Use `--dry-run` to preview and `--replace` only to update a different existing file.

## Capture and compare flows

```sh
pour crawl https://example.org --board studio --flow first-visit --pages 3
pour crawl https://example.org --board studio --flow mobile --routes /,/pricing --mobile
pour diff studio @gallery/studio --json
```

Crawl follows same-origin links in discovery order or visits the listed paths in order. It captures 1440 × 900 screens (390 × 844 with `--mobile`), titles, URL captions and a combined guide. A changed flow needs a new slug. Dry runs still load pages. All requests stay on the starting origin, including assets and redirects. The default is five pages, the limit is twelve, and timeouts are 14 seconds per page and 72 seconds overall. For a local test only, set `POUR_CRAWL_TEST_ORIGIN` to the exact loopback origin including port.

Diff compares local slugs and offline follow references. It reports nearest swatches in both directions in OkLab units, font and type scale changes, flow and step counts, and shared, removed and added visual SHA-256 hashes. Use `pour sync` to refresh the cache. MCP exposes `crawl_flow` and `diff_boards`.

## Curate a collection

```sh
pour board create warm-print --smart --query poster --tag print --kind save --mood warm --color '#dc1f3a' --title "Warm posters"
pour board show warm-print --json
pour search --board warm-print --json
pour dedupe --threshold 6 --json
pour tag add studio "$ID,$OTHER_ID" --tags print,reference --dry-run
pour tag remove studio "$ID,$OTHER_ID" --tags print
pour move "$ID" --from studio --to archive --section Posters --dry-run
pour flow edit-step studio signup --index 0 --item "$ID" --screen-name Intro --caption "Start here"
pour flow move-step studio signup --index 0 --to 1 --item "$ID"
```

A smart board stores its filters in `board.json`. Every filter is optional. All must match. Listing or showing boards resolves the current items and flows across regular boards. Use `--kind save`, `note`, `flow` or `styleguide`. These views are private and read-only. Search the view to find the source board for each match. Smart boards do not add copies to the index or library totals.

`dedupe` groups saves connected by pairs at most 6 bits apart in their 64-bit dHashes and within 0.10 OkLab units. Palette distance averages the two weight-adjusted distances to the nearest swatches. Choose a bit threshold from 0 to 64 or restrict the scan with `--board SLUG`. Review each cluster before deciding what to keep. Two members can be linked through a third.

Tag changes apply to the whole selection or none of it. A move preserves metadata and the item ID, clears its old cover and removes matching steps from source flows. Preview the counts before moving. A conflicting copy on the destination is refused. Use the same source and destination to change just the section. If interrupted, run `pour reindex` to finish recovery. Flow positions start at zero. Include `--item ID` to guard against a stale step index.

## Manage the collection

```sh
pour delete "$ID" --board studio --dry-run
pour delete "$ID" --board studio
pour restore "$ID" --board studio
pour board publish studio --visibility private
pour board delete studio
pour board restore studio
pour reindex
```

Boards start private. Visibility may be private, unlisted or public. The board manifest is the source of truth. Rebuild the SQLite index after manual edits. Exact duplicates share SHA-256 blobs and 400 and 960 pixel PNG previews. Repeating a save in the same board keeps its original metadata. Deleting a screen removes matching steps. Restore brings them back if the affected flows have not changed. Restore multiple deletions in reverse order. Use `pour purge "$ID" --board studio --yes` or `pour board purge studio --yes` to remove trash records permanently. Shared blobs and previews remain on disk.

Run `pour doctor --json` to check live and trashed manifests, original SHA-256 hashes, both previews and SQLite rows. Inspect `ok` and the reported paths. `pour doctor --fix --dry-run` previews repairs. `pour doctor --fix` resolves any interrupted move, rebuilds a stale or damaged index and regenerates missing or corrupt previews from verified originals. Restore damaged originals from a backup. Run the check again to confirm recovery.

Save a revision with `pour snapshot create studio first --note "Before edits"`. Use `pour snapshot list studio` and `pour snapshot diff studio first` to see what changed. Preview `pour snapshot restore studio first --dry-run` before restoring, since visibility also rolls back. Restore verifies original bytes and saves a safety snapshot before changing the board.

`pour gc` previews orphan counts and reclaimable bytes. Only `pour gc --yes` deletes unreferenced media, and `--dry-run` always wins. It keeps every hash used by a live board, a trashed board, a snapshot on either or a trashed item. Collection stops on invalid reference records or pending recovery. Unrecognized filenames are left alone.

Add `--dry-run` to preview a mutation. Use `--json` for compact output. Exit codes are 0 for success, 1 for failure, 2 for usage, 3 for missing resources, 4 for refusal or contention and 5 for a stopped service.

[Contributor guide](AGENTS.md) · [Issues](https://github.com/wlkr-si/pour/issues) · [MIT license](LICENSE)

## Move boards between machines

```sh
pour bundle create studio --out studio.pourpack
pour bundle import studio.pourpack --into studio-copy --dry-run
pour bundle import studio.pourpack --into studio-copy
pour merge ./other-library --board studio --dry-run
pour merge ./other-library --board studio
```

A `.pourpack` is a deterministic ZIP with a versioned SHA-256 manifest, board, ordered flow files, original media, both preview sizes and optional `design.md`. Notes and styles travel with the board. Share it only with people who may see the original files, notes and source URLs. Hashes check integrity. They do not establish who made the bundle.

Create accepts `-o` or `--out` and requires `--replace` for different output. Import verifies the entire bundle before installing a private board, refuses links and unexpected paths, and never replaces a different board. The limits are 8,192 entries, 128 MB per entry and 256 MB uncompressed per bundle, including up to 16 MB of board JSON and 8 MB of design text.

Merge reads another initialized library. Omit `--board` for all regular boards. Smart searches stay local and are excluded from transfers. Each source board must fit the transfer limits. New boards are private. Existing boards keep their visibility, title, item edits and design file. Review the destination before merging into a published board. Equal hashes share media. Conflicting flow names receive `-import`, then `-import-2` and so on. A dry run previews additions and conflicts. Multi-board merges preflight every board and commit one board at a time. A repeated merge can resume after an interruption.

## Share a board

```sh
pour init --handle gallery --display-name "Gallery" --node-url http://127.0.0.1:4190
pour board publish studio
pour serve --port 4190
```

Open the node at its root or at `/b/studio/`. The server listens on loopback unless started with `--public`. Only public boards, their optional `design.md` and their media are served. Unlisted boards stay local in this alpha. Publishing includes original files and source URLs. Review them before sharing. Use a separate site origin for untrusted media and an HTTPS reverse proxy for remote access.

```sh
pour export --static public-site
pour follow http://127.0.0.1:4190
pour sync
pour following --json
pour board create inbox
pour repour @gallery/studio --into inbox
```

Export to an empty directory and serve it at a domain root. Preserve `.well-known`. Serve extensionless thumbnails as PNG and configure safe content types and sandbox headers for original blobs. Dynamic serving reads the repository's `web` directory next to `build`. Set `POUR_WEB` to its absolute path if moving the executable.

Set your profile with `pour profile --display-name Studio --bio "Interface studies" --website https://example.org --pin-boards studio`. Only public pins appear in `/profile.json`. Live nodes provide oEmbed discovery for public boards, accept board and flow links at `/oembed.json?url=ENCODED_URL` and render `/b/studio/sheet.png`. Preview the public Taste Card data with `pour stats --public --json`. Live nodes serve `/taste.png` across public boards and `/b/studio/taste.png` for one public board. Add `--with-sheets` to a static export to include the same posters.

Both serving and static export include an Atom feed of public boards and the 50 latest saves at `/feed.xml`, and 1200 × 630 social previews at `/og.png` and `/b/studio/og.png`. Set the public origin with `pour init --node-url` for absolute share links. The renderer uses Geist 500 outlines from the bundled font under the [SIL Open Font License](brand/fonts/OFL.txt).

Follow keeps board manifests and thumbnails offline. Repour downloads the original, checks SHA-256 and saves attribution. Append an item ID to `@gallery/studio` to copy one save. A direct board URL also works. Set `POUR_REGISTRY` to resolve handles outside the local cache. Claiming a handle and setting a local display name are separate actions.

## Claim and discover

Start a development registry in a separate library. With all Clerk variables unset it accepts local development sessions on loopback only. Keep it off public networks, including reverse proxies.

```sh
POUR_HOME="$HOME/.pour-registry" pour registry serve --port 4191
```

In the creator library, run the following while your node serves port 4190. The claim challenge is public once added to the manifest. Keep the development session in the same library for verification.

```sh
export POUR_REGISTRY=http://127.0.0.1:4191
challenge=$(pour claim @gallery --node-url http://127.0.0.1:4190 --json | jq -r .claim_token)
pour init --handle gallery --claim-token "$challenge" --node-url http://127.0.0.1:4190
pour verify @gallery
pour registry refresh
pour discover --color '#dc1f3a'
pour discover --tag onboarding --kind flow
pour follow @gallery
```

Visit the registry at `/`, `/u/gallery` or `/discover`. After publishing, `pour registry refresh` posts the creator’s handle to `/api/handles/refresh` using the same session. This checks the verified origin and ownership challenge again. Only verification can change the origin. Operators can run `pour registry refresh --all` with the registry’s `POUR_HOME` to update verified accounts one at a time. Unreachable nodes remain cached and appear under `skipped`.

`pour follow @design.example.org` reads the node manifest directly from `https://design.example.org/.well-known/pour.json`. The domain remains the local follow name even when the creator uses a short handle. Verified HTTPS origins also appear as `domain_alias` on registry profiles and boards.

The registry limits checks, claims, verification and refresh separately. A 429 response includes `Retry-After` in seconds. Each IP gets 30 checks or 12 writes per route in a burst, with one token returning every 0.5 or 5 seconds. Signed-in subjects get 20 checks or 6 writes, refilling every 0.5 or 10 seconds. Only set `POUR_TRUST_PROXY=1` behind a trusted loopback reverse proxy that sets the last `X-Forwarded-For` address. This option refuses `--public`. Blood’s request API omits the peer address, so direct connections share a conservative IP bucket and forwarded headers are ignored by default.

The registry keeps handle records, board metadata and links. Images load from creators. `pour discover --cache` downloads cover thumbnails to the viewer's library. Claim and discovery commands accept `--registry URL`. Browser and CLI development sessions are separate.

### Optional Clerk adapter

For a configured instance use Node 22 or newer, run `npm ci --prefix engine/clerk --ignore-scripts`, and set `CLERK_PUBLISHABLE_KEY`, `CLERK_SECRET_KEY`, `CLERK_JWKS_URL` and the HTTPS origin in `POUR_REGISTRY`. Use the JWKS endpoint on the Clerk frontend domain. The isolated adapter uses the Clerk backend SDK to verify session tokens and check the active session. Set `POUR_SESSION` to a valid session token for authenticated CLI calls. The local development flow has been exercised. Live Clerk sign-in and public deployment remain unverified. Use a trusted proxy with rate limits and HTTPS. Configured node indexing accepts HTTPS hosts with public IPv4 addresses, no redirects, up to 100 boards and 32 MB of board metadata per verification.

## Native window and automation

Build the pinned Rune app with Rust on macOS or Linux. The window connects to the same library through the owner-only socket in `$POUR_HOME/run`. Use `POUR_APP` to specify a custom executable.

```sh
(cd app && cargo build --locked --release -j 4)
POUR_JOBS=4 ./tools/check
pour start
pour window show wall
pour window tree --json
pour window press search-input
pour window type Welcome
pour window wait Welcome
pour window key backspace
pour window press close-search
pour window press tab-flows
pour window wait Flows
pour window scroll 120
pour window shot current.png
pour window close
pour shot wall.png --page wall --theme dark --size 1280x800 --tree --json
pour shot flows.png --step "press tab-flows" --theme light --tree --json
pour stop
```

Use `pour daemon` to run in the foreground. `window show` starts the daemon if needed and opens Rune inactive. Offscreen shots have their own inspector socket and stop any daemon they started. Use `--replace` to overwrite an existing PNG. The four pages are wall, pinboard, flows and discover. Use `pour pin studio "$ID" --x 120 --y 90` to place a card. Window requests use the Rune inspector at `run/window.sock`. Local library requests use one newline-delimited JSON object per connection to `run/pour.sock`, for example `{"args":["board","list"]}`.

## Web clipper

Start `pour serve` on loopback and load the unpacked `clipper` directory in a Chromium browser. Enter the contents of `$POUR_HOME/clipper.token` in its popup, choose the same port and pick a board. Keep this token private. The clipper can save an image from the context menu, capture the visible tab, record an ordered flow or collect computed styles. Each step saves an image immediately. Finishing the recording adds the flow.

The loopback server accepts an authenticated `GET /api/boards` and JSON posts to `/api/clip`, `/api/note`, `/api/styleguide` and `/api/flow`. For a quote, post `{"board":"studio","text":"Look twice.","author":"Studio","source_url":"https://example.org/","tags":["type"]}` to `/api/note`. Only `board` and `text` are required. It also accepts `/api/clip/image`, `/api/clip/styleguide` and `/api/clip/flow-step`. Use a bearer token and an extension or loopback origin. These endpoints are disabled with `--public`. Keep them out of any reverse proxy.

## Agent integration

Run `pour describe --json` for command syntax, flags, exit codes and tool schemas. `pour skill` prints the bundled [agent guide](skills/pour/SKILL.md). To use MCP, configure a stdio server with the absolute path to the Pour executable, the argument `mcp` and the same `POUR_HOME` as your CLI. No HTTP listener is needed. Connect only a trusted client with permission to read local paths and save references.

MCP `list_boards` returns counts and smart filters. Pass `board` to resolve one board. Use `create_smart_board` to save a search. `dedupe` returns compact clusters with each source board, ID and title. `doctor` supports `fix` and `dry_run`. For `tag_items`, pass `action` (add or remove), `board`, `ids` and `tags` as strings. For `move_item`, pass `item_id`, `from`, `to` and optionally `section`. The daemon accepts the same argument arrays as the CLI for curation, flow edits, bundle creation and token export. It also accepts `tag_items` and `move_item` as aliases for `tag` and `move`. Garbage collection is CLI-only.

`status` reports the local collection. `search_visual` accepts a query or a similar item ID. `search_by_color` accepts hex colors. Both searches return the first 20 matches and a total count. `get_flow` returns screen steps. `save_item`, `follow_node` and `repour` accept `dry_run`. Use `tools/list` for exact arguments.

## Design packs and recipes

```sh
pour pack studio --dry-run --json
pour pack studio
pour pack studio --out studio-kit --publish
pour recipe studio recipes/screens.js --json
pour recipe studio recipes/css.js --out studio.css
pour recipe studio recipes/tailwind.js --out theme.css
pour recipe studio recipes/rune.js --out palette.rs
pour recipe studio recipes/swiftui.js --out Palette.swift
```

`pack` writes `DESIGN.md`, `tokens.json` and the complete board manifest in `references.json` under the board's `pack` directory or a directory of your choice. Each reference contributes equal weight. Nearby colors are grouped in OkLab, then the largest eight groups are normalized. The brief keeps captured families and sizes separate and preserves ordered flow annotations. It leaves semantic roles such as primary color for the designer. Inspect source URLs and notes before sharing.

`--publish` also copies the brief to the board's `design.md`. Only a public board exposes that file. Existing files with different contents require `--replace`. The MCP tool `compile_design_md` accepts a board slug and optional `dry_run`. It uses the local pack directory and cannot publish.

A recipe defines `function recipe(board, tokens)` and returns text or a JSON value. Without `--out`, the result stays on stdout. The [examples](recipes/) include a smart view restricted to screens used in flows. The [vendored Psychoscript VM](vendor/psychoscript/README.md) runs with no host functions, filesystem, network, clock or randomness. Recipe source is limited to 64 KiB and board JSON to 8 MB. Execution has a 1.5 second deadline and a four million step limit. Review generated files before using them.
