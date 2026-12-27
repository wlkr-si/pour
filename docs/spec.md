# Pour — Architecture and Product Spec

Pour is a local-first visual board, UI flow library, and decentralized taste network — combining the feel of Cosmos, Pinterest, and Mobbin with an open self-hosted protocol where you claim your `@handle`, host your own library, and share visual boards with both people and coding agents.

## Product philosophy: small and big at the same time

- **Small (100% local, zero account):** one fast Blood binary and native Rune desktop app. Everything you save lives in plain folders on disk with a SQLite index. Works completely offline forever.
- **Big (decentralized visual web):** your library is also your public visual site whenever you choose to publish. Claim a `@handle` on the lightweight registry, host your own node via `pour serve` or zero-cost static export (`pour export --static` to GitHub Pages, Cloudflare Pages, or object storage), and own everything you host and post. The public registry never stores anyone's media — it resolves `@handle -> node_url`, verifies node ownership, and indexes public board metadata so anyone can discover, follow, and repour across the network.

## Launch focus

The [web and Mac launch](../wiki/launch.md) follows one reference through the product. Find something worth keeping, follow its creator, collect it privately, and give an agent the context to use it. Publish only the boards you choose. A person can reserve a handle before setting up a site. A private library always works without an account.

The current desktop target is Rune on macOS. Use the [manual](README.md) for shipped behavior. The original milestones below include longer-term design targets.

## Priority order

Build strictly in this order so each milestone ships a real, runnable, visually provable layer before starting the next:

1. **P0 — Blood core, local store, visual indexing, and Mobbin flows**
2. **P0 — Open decentralized node protocol, self-hosting (`pour serve`), static export (`pour export --static`), follow, and repour**
3. **P0 — Viral "Claim your `@handle`" registry, Clerk-ready auth (with local dev fallback), and community discovery web viewer**
4. **P0 — Native Rune desktop app (`app/`) with masonry wall, infinite pinboard, Mobbin flow strip, Following/Discover feed, and full agent-operable window driving (`shot` + `window`)**
5. **P1 — Chromium web clipper extension (clip images, element shots, computed site style guides, and multi-step UI flows straight to local `pour`)**
6. **P1 — Agent-first CLI and stdio MCP server (`save`, `search`, `search_by_color`, `get_flow`, `follow`, `repour`, `publish`)**
7. **P2 (lower priority, stretch) — AI Aesthetic Pack / `DESIGN.md` compiler and Psychoscript custom recipes/exporters**

---

## 1. On-disk library and visual engine (`core/` + `engine/`)

Default library root: `$POUR_HOME` (or `~/.pour`).

```text
<library>/
  pour.json
  index.sqlite
  blobs/<sha256[0..2]>/<sha256>.<ext>
  thumbs/<sha256>_400.webp (or .png)
  boards/<slug>/
    board.json
    flows/<flow-slug>.json
    styleguide.json
    design.md
  following/<handle>/
    manifest.json
    boards/<slug>.json
    thumbs/
  trash/
```

### Content types

- **Visual saves:** PNG, JPEG, WebP, GIF, SVG, MP4/WebM clips, font specimens, and captured webpage cards.
- **Mobbin-style UI flows:** ordered sequences of screens (`Flow { id, slug, title, app_name, steps }`) with screen names, annotations, and optional interaction notes.
- **Style guides:** structured color tokens, font families, type scale, radii, and spacing captured from live websites or hand-authored.
- **Boards:** curated collections (`private`, `unlisted`, or `public`) containing saves, flows, tags, and an optional `design.md`.

### Visual intelligence (pure Blood)

- **Content addressing:** SHA-256 hash on ingest for exact dedupe and immutable `/blobs/<sha256>` addressing.
- **OkLab palette extraction:** quantize each image into 5 dominant swatches stored as `{ hex, l, a, b, weight }` for perceptually accurate color search (`pour search --color "#dc1f3a"`).
- **Perceptual hash (dHash / pHash):** 64-bit perceptual fingerprint for near-duplicate detection and visual similarity search (`pour similar <item-id>`).
- **Fast thumbnails:** pre-generated width-normalized thumbnails (400px and 960px) so masonry walls scroll at 120fps in Rune and load instantly on the web.
- **Safe deletion:** deleting any board or item moves it to `trash/` for `pour restore`; permanent purge requires `--yes`. Mutating commands support `--dry-run` and report `changed: true|false`.

---

## 2. Open decentralized node protocol

Every public Pour node (whether served dynamically by `pour serve` or exported statically by `pour export --static`) exposes the exact same read-only HTTP contract:

- `GET /.well-known/pour.json` — node manifest (`protocol: 1`, `handle`, `display_name`, `bio`, `avatar_hash`, `node_url`, `claim_token`, `boards[]`, `updated_at`).
- `GET /boards/<slug>/board.json` — full public board manifest (items, flows, OkLab swatches, tags, blob hashes, attribution links for repoured items).
- `GET /boards/<slug>/design.md` — optional board `DESIGN.md` brief.
- `GET /blobs/<sha256>` and `GET /thumbs/<sha256>` — immutable media served directly by the owner's node.
- `GET /` and `GET /b/<slug>` — clean, zero-JS-required editorial HTML/CSS web viewer for humans (masonry wall, Mobbin horizontal flow strip, OkLab palette bar, copyable board URL, "Follow in Pour" and "Repour" actions, and the studio footer below the fold).

### Decentralized social mechanics

- **Follow (`pour follow @handle` or `pour follow https://node.example`):** resolves the handle via the registry (or direct URL), fetches `/.well-known/pour.json` and public `board.json` files, caches manifests and thumbnails locally so your feed works offline, and merges followed boards into your local Following stream.
- **Repour (`pour repour <remote-board-or-item> --into <local-board>`):** downloads the blob into your own local library and records `source: { handle, node_url, board_slug, item_id }` attribution. You now host your own copy.
- **Static export (`pour export --static <dir>`):** emits the complete protocol files, thumbnails, blobs, and interactive browser viewer into a static directory ready for GitHub Pages, Cloudflare Pages, or any static host.

---

## 3. Viral "Claim your `@handle`" registry and discovery hub

Built into the same Blood server (`pour registry serve`) with an editorial web UI designed for viral sharing:

- **Instant handle availability check and reservation:** big, unmistakable `@yourname` claim bar on the front page ("Claim your `@handle` before it's gone"), live availability check, reserved-handle validation (3–24 lowercase alphanumeric + hyphen/underscore, no leading/trailing dash), and instant shareable profile card (`/u/<handle>`).
- **Auth architecture (Clerk-ready, zero-config local fallback):**
  - Production mode uses **Clerk** (`CLERK_PUBLISHABLE_KEY`, `CLERK_SECRET_KEY`, `CLERK_JWKS_URL`) for one-click X / GitHub / email sign-in and session verification.
  - Local/offline dev mode (when Clerk env vars are unset) enables a clean local dev-session sign-in so the entire claim -> verify node -> publish -> discover flow runs and can be proved end to end locally with zero external keys.
- **Node ownership verification:** after claiming `@handle`, the registry issues a `claim_token`. Putting it in your node's `/.well-known/pour.json` (via `pour init --handle <handle> --claim-token <token>`) and clicking Verify proves you control the node URL.
- **Zero media hosted on the registry:** the registry stores only handles, verified `node_url`s, and indexed public board metadata (titles, tags, OkLab palette swatches, thumbnail URLs pointing to the owner's node, repour counts). Each creator hosts and is responsible for their own media.
- **Discovery and cult-following features:** browse trending and recent public boards, filter across the entire network by **OkLab color swatch**, **UI pattern tag** (onboarding, pricing, dark-mode, typography, nav, dashboard), or **content kind** (saves, Mobbin flows, style guides), and copy a one-line `pour follow @handle` command.

---

## 4. Native Rune desktop app (`app/`)

Built in Rust solely as a thin shell around `anomalyco/rune` (`rev = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a"`, `features = ["tooling"]`) talking to the local Blood `pour` daemon over a private Unix socket (`$POUR_HOME/run/pour.sock`).

### Views (editorial gallery-first aesthetic)

- **Wall (Cosmos / Pinterest view):** responsive multi-column masonry grid with hairline metadata, instant hover palette dots, and keyboard navigation.
- **Board / Pinboard (PureRef / freeform view):** zoomable, pannable 2D canvas where items can be arranged freely and saved per board.
- **Flows (Mobbin view):** horizontal sequence strip for multi-screen UI flows with step captions, side-by-side comparison, and screen-name jump bar.
- **Discover / Following:** unified feed of everyone you follow plus community boards from the registry, with one-click Repour.
- **Inspector drawer:** full OkLab palette strip (click any hex to copy or search similar), source URL, tags, flow membership, and style-guide tokens.

### Agent-operable window contract

- Opens Rune's inspector socket in `$POUR_HOME/run/window.sock`.
- Launches with `RUNE_OPEN_INACTIVE=1` so agents never steal window focus.
- Every control has a plain, lasting key (`tab-wall`, `tab-pinboard`, `tab-flows`, `tab-discover`, `search-input`, `color-filter`, `btn-new-board`, `btn-repour`, etc.).
- Supports `pour shot <out.png> --page <wall|pinboard|flows|discover> --theme <dark|light> --size 1280x800 --tree` offscreen with no visible window, and `pour window show|close|press|type|key|scroll|wait` against the live window.

---

## 5. Chromium web clipper (`clipper/`)

A lightweight Manifest V3 Chromium extension that posts directly to the local `pour` daemon (`http://127.0.0.1:4190`, authenticated by a per-install local bearer token stored in `$POUR_HOME/clipper.token`):

- Right-click any image -> **Save to Pour** (choose board).
- Popup actions:
  - **Clip visible / full-page screenshot** into a board.
  - **Record UI Flow (Mobbin mode):** start a flow capture, click through pages/states, capture each screen with one hotkey, stop to save an ordered `Flow`.
  - **Extract Style Guide:** inspect computed DOM fonts, colors, border radii, and spacing on the current page and attach as a `StyleGuide` item.

---

## 6. Agent-first CLI and MCP server (`cli/`)

Every capability works from the command line with `--json` output, stable error `code`s, and clean exit codes (`0` ok, `2` usage, `3` not-found, `4` refused/busy, `5` not-running, `1` failed):

- `pour init [--handle NAME] [--node-url URL]`
- `pour status --json`
- `pour board list|create|show|delete|publish`
- `pour save <file-or-url> --board <slug> [--tags ...] [--source-url ...]`
- `pour flow create|add-step|show <board> <slug>`
- `pour search [query] [--color HEX] [--tag TAG] [--kind save|flow|styleguide]`
- `pour similar <item-id>`
- `pour serve [--port 4190] [--public]`
- `pour export --static <dir>`
- `pour follow <@handle|url>` / `pour sync` / `pour repour <ref> --into <board>`
- `pour registry serve [--port 4191]` / `pour claim <@handle> --node-url <url>`
- `pour shot <path.png> ...` / `pour window show|close|press|type|key|scroll|wait`
- `pour describe --json` / `pour skill`
- `pour mcp` — compact stdio MCP server exposing `list_boards`, `search_visual`, `search_by_color`, `get_flow`, `save_item`, `follow_node`, and `repour`.

---

## 7. Lower-priority stretch (P2 — only after P0 and P1 are built and proved)

- **AI Aesthetic Pack / `DESIGN.md` compiler (`pour pack <board>`):** synthesizes board OkLab palettes, style guides, and flow annotations into a structured `DESIGN.md` and token JSON for coding agents.
- **Psychoscript recipes (`anomalyco/psychoscript`):** confined JS scripts for smart boards and custom exporters (Tailwind v4, CSS variables, Rune themes, SwiftUI tokens).

---

## Visual design direction

- Gallery-first, calm, editorial minimalism inspired by Cosmos and Anomaly's hardware-sharp craft: near-black obsidian ground (`#0B0B0C`) in dark mode and warm gallery paper (`#F7F6F3`) in light mode, hairline `1px` borders, generous breathing room around visual saves, restrained typography (`Geist` / `Inter` + `Geist Mono` for hex codes, handles, and metadata), and zero decorative clutter so the user's imagery and palettes carry all the color.
- Once the Rune and web surfaces exist, document the exact measured tokens in root `DESIGN.md` using `create-design-md`.
