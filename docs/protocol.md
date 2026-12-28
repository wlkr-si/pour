# Open Pour Protocol v1

A Pour node serves public boards and their media from its own HTTP origin. Clients can follow that origin directly or resolve a handle through the metadata registry at `https://pour.sh`. A `.pourpack` transfers a regular board between libraries as a ZIP file.

## Public node

Start with `GET /.well-known/pour.json`. Require `protocol: 1`, then fetch the board documents identified by `boards`. Resolve paths against the node origin. A board or flow slug is 1–80 ASCII lowercase letters, digits, underscores or hyphens and may not start or end with a hyphen. A SHA-256 address is exactly 64 lowercase hexadecimal characters.

| GET path | Live node response on success (HTTP 200) |
| --- | --- |
| `/.well-known/pour.json` | JSON `NodeManifest`, including the current `claim_token` value |
| `/profile.json` | JSON `NodeManifest` with `claim_token` set to `""` |
| `/boards/<slug>/board.json` | JSON `Board` for the published slug |
| `/boards/<slug>/design.md` | Optional UTF-8 Markdown, `text/markdown; charset=utf-8` |
| `/blobs/<sha256>` | Original bytes with the item's `mime`. The SHA-256 of the bytes is the URL digest. |
| `/thumbs/<sha256>` | 400px-wide PNG preview, `image/png`. The URL uses the original's digest. When supplied, the item's `thumb_sha256` is the digest of the preview bytes. Style guides have no preview. |
| `/previews/<sha256>` | Gallery preview for a public save, derived from the same 400px PNG. Returns `image/jpeg` when the image is opaque and the JPEG is smaller, or `image/png` otherwise. Use `/thumbs/<sha256>` for the bytes identified by `thumb_sha256`. |
| `/og.png` | 1200 × 630 profile card, `image/png` |
| `/b/<slug>/og.png` | 1200 × 630 board card, `image/png` |
| `/b/<slug>/sheet.png` | 2400px-wide board contact sheet at variable height, `image/png`. Uses four columns, light theme and a palette strip when colors are available. |
| `/taste.png` | 1600 × 900 public library Taste Card, `image/png` |
| `/b/<slug>/taste.png` | 1600 × 900 public board Taste Card, `image/png` |
| `/feed.xml` | Atom feed, `application/atom+xml; charset=utf-8`. One entry per public board followed by up to 50 of the newest items across those boards. Board entries link to `/b/<slug>/`. Item entries link to the original blob. |
| `/oembed.json?url=<encoded-board-url>` | JSON `Embed` describing a public board or a flow on it |
| `/`, `/index.html`, `/b/<slug>`, `/b/<slug>/`, `/b/<slug>/index.html` | HTML profile or public board viewer |

Live application responses carry `X-Content-Type-Options: nosniff`. Successful blob, thumbnail and gallery preview responses carry `Cache-Control: public, max-age=31536000, immutable`. Blob responses also carry `Content-Security-Policy: sandbox; default-src 'none'`. Both Taste Card routes use `Cache-Control: no-store`.

Only `public` boards appear in the manifest, profile, feed and library Taste Card. Requests for a private or unlisted board's viewer, JSON, design brief, oEmbed or board-specific images return HTTP 404 when otherwise valid. A media file stays accessible while any public board references it.

Successful live GET responses for the non-HTML resources in the table send `Access-Control-Allow-Origin: *` and omit `Access-Control-Allow-Credentials`. HTML viewers are outside that wildcard policy, as is the node's `/api/*`. The loopback API returns HTTP 403 `refused` for an untrusted web origin and HTTP 401 `unauthorized` for an allowed read or write with a missing or invalid bearer token. An allowed Chromium extension origin receives `Access-Control-Allow-Origin` set to that exact origin. The creator Caddy proxy returns HTTP 404 for `/api/*` before forwarding. A node run with `--public` also returns HTTP 404 for those routes. Registry API routes belong to the separate registry service.

The oEmbed request must contain exactly one `url` parameter. Its decoded value is the node's configured origin followed by `/b/<slug>` with an optional trailing slash. A board URL may carry `?embed=1`. To address a flow, append `?flow=<flow-slug>`, optionally with `embed=1` in either order. If a node has no configured origin, the live server supports oEmbed only when the request's `Host` matches `localhost` or `127.0.0.1` and the listening port. It also accepts either host without a port on port 80. The iframe always targets the trailing-slash board URL with `?embed=1` and appends `&flow=<flow-slug>` for a flow.

A malformed oEmbed query, a URL outside the configured board origin and path prefix, or an unusable configured origin produce HTTP 400 `usage`. Unknown public boards and flows produce HTTP 404 `not-found`. The application returns 404 for missing public routes, 403 `refused` for refused operations and 500 for internal failures. Handled application errors carry `code`, `message` and `changed: false`. An I/O error reading a backing file can return HTTP 500 with `{"code":"failed","message":"Cannot read resource"}` even when a manifest advertises the resource.

Static exports include the manifest, profile, board JSON, exported media, Atom feed, social cards, HTML and available design briefs for public boards. `pour export --static DIR --with-sheets` adds board contact sheets and board Taste Cards, adds the library Taste Card when at least one public board exists, and advertises `sheets: true`. Static exports omit `oembed` and have no oEmbed or `/api/*` handlers. Board viewers are written as `/b/<slug>/index.html`. The host controls status codes, headers and any redirect from `/b/<slug>` to `/b/<slug>/`.

Static exports keep `/thumbs/<sha256>` and add `/previews/<sha256>.jpg` when a smaller JPEG is available. The generated HTML links to the JPEG when present and to the PNG otherwise. A live node reads `$POUR_HOME/thumbs/<sha256>_400.png` to serve both formats. Both preview paths use the original's hash as the address.

The generated `_headers` file sets wildcard CORS on `/.well-known/*`, `/profile.json`, `/boards/*`, `/thumbs/*` and `/blobs/*`. It sets `Content-Type: image/png` on thumbnails and `Content-Security-Policy: sandbox; default-src 'none'` and `X-Content-Type-Options: nosniff` on originals. Configure equivalent headers on hosts that ignore `_headers`, and configure the host to serve each extensionless original with the item's `mime`. With `--strip-exif`, the exporter clears item `exif` fields, strips metadata from JPEG blobs and recalculates their hashes and item IDs. It copies their preview bytes to the new hash paths and updates affected cover and flow step references.

## JSON schemas

JSON text is UTF-8. `string[]` is an array of strings, `number` is a floating-point value and `uint64` is an unsigned 64-bit JSON integer. Use an integer representation that preserves all 64 bits of fields such as `phash`. Fields in the tables are required unless a default or omission is listed. Defaults apply when a key is absent. Fields marked “omitted if empty” or “optional” are omitted by the writer when empty or unset. Times in `updated_at` and `created_at` are Unix milliseconds.

### NodeManifest

| Field | Type, default and meaning |
| --- | --- |
| `protocol` | `uint64`, default `1`. Reference peer clients require an explicit value of `1`. |
| `handle`, `display_name` | Strings. An unclaimed node may use an empty `handle`. |
| `bio`, `website` | Strings, default `""`, omitted if empty |
| `pinned_boards` | `string[]`, default `[]`, omitted if empty. Pins are restricted to slugs in `boards`. |
| `sheets` | Optional boolean, true on live nodes and static exports that include sheets |
| `oembed` | Optional boolean, set on live nodes according to whether the request has a usable oEmbed origin |
| `design_boards` | Optional `string[]`, public board slugs with a `design.md`. Live and static nodes emit an array, which may be empty. |
| `node_url` | String containing the node origin. A node without a configured origin can emit `""`. |
| `avatar_hash` | String, default `""` |
| `claim_token` | String, default `""`. Registry ownership challenge. |
| `updated_at` | `uint64`, default `0`. Live and static manifests use the maximum of the configured value and all public items' `created_at` values. |
| `boards` | `string[]`, default `[]`. Reference peer clients require the field and reject duplicates. |

### Board

| Field | Type, default and meaning |
| --- | --- |
| `slug`, `title` | Strings |
| `owner`, `node_url`, `description` | Strings, default `""`. When reading a board from a node, use the node origin and manifest for its identity. The cached Following view fills in the effective owner and origin. |
| `visibility` | String, `local`, `private` (default), `unlisted` or `public`. The public protocol serves only `public`. |
| `cover_item_id` | String, default `""`, omitted if empty. When present, it identifies an item on the board. |
| `items` | `Item[]`, default `[]`. Reference peer clients require this field. Item IDs are unique within the board. |
| `flows` | `Flow[]`, default `[]`. Flow slugs are unique within the board. |
| `tags` | `string[]`, default `[]` |
| `smart` | Optional local filter object. Smart boards are private and carry empty item and flow arrays and no cover. They are excluded from public nodes and `.pourpack` transfers. |

### Item

| Field | Type, default and meaning |
| --- | --- |
| `id` | String of 16 lowercase hexadecimal digits, unique on the board. See item identity below. |
| `kind` | String, `save`, `note` or `styleguide` |
| `title` | String |
| `hash` | String, SHA-256 of the original blob |
| `mime` | String, media type from the table below. A `note` uses `image/svg+xml`. A `styleguide` uses `application/json` and carries a `StyleGuide` object. A `save` can use any listed type except `application/json`. |
| `thumb_sha256` | String, default `""`, omitted if empty. SHA-256 of the 400px preview when present. |
| `x`, `y` | Nullable numbers, default `null`. Pinboard coordinates. |
| `width`, `height` | `uint64`, default `0`. Media pixel dimensions. |
| `note`, `author`, `section` | Strings, default `""`, omitted if empty |
| `caption` | String, default `""`, omitted if empty. Up to 2,048 UTF-8 bytes. |
| `source_url` | String, default `""`. Original reference URL. |
| `tags` | `string[]`, default `[]` |
| `palette` | `Swatch[]`, default `[]`. Up to 32 swatches for a save or note accepted by the reference peer and bundle readers. |
| `exif` | Optional `Exif` |
| `phash` | `uint64`, default `0`. Perceptual fingerprint. |
| `styleguide` | Nullable `StyleGuide`, default `null`. Only style guide items carry an object. |
| `source` | Nullable attribution object, default `null`. A repour records four strings, `handle`, `node_url`, `board_slug` and `item_id`. |
| `original_source` | Optional attribution with the same four fields as `source`. When copying a repour, `source` names the immediate creator and `original_source` retains the earliest credit supplied by the public board. Pour never follows this credit to fetch media. |
| `created_at` | `uint64`, default `0` |

**Item identity.** Use each item's `id` for links and flow steps. Use the full `hash` for its original and previews. The usual ID is the first 16 characters of the hash. Two creators can use the same image, so a board may hold several distinct references to one file. A credit is identified by its source node URL, board slug, source item ID and file hash. A new title or handle does not create a second reference to the same source.

When an existing record occupies the usual ID, a credited item can instead use the first 16 lowercase hexadecimal digits of the SHA-256 digest of the compact UTF-8 JSON array `[source.node_url,source.board_slug,source.item_id,hash]`. Existing references keep their IDs, including after the first item is removed. Read these boards or their archives with Pour 0.3.0 or later. Earlier versions reject boards containing the alternative IDs.

| MIME type | File extension in caches and bundles |
| --- | --- |
| `image/jpeg` | `jpg` |
| `image/png` | `png` |
| `image/gif` | `gif` |
| `image/webp` | `webp` |
| `image/svg+xml` | `svg` |
| `application/json` | `json` |
| `text/html` | `html` |
| `video/mp4` | `mp4` |
| `video/webm` | `webm` |
| `font/ttf` | `ttf` |
| `font/otf` | `otf` |

### Flow and Step

| Schema | Field | Type, default and meaning |
| --- | --- | --- |
| Flow | `id` | String, `<board-slug>-<flow-slug>` |
| Flow | `slug`, `title` | Strings |
| Flow | `app_name` | String, default `""` |
| Flow | `tags` | `string[]`, default `[]` |
| Flow | `steps` | `Step[]`, default `[]`. Order is the sequence of screens. |
| Flow | `source_digest` | Optional SHA-256 of the compact JSON array containing the verified creator handle, node base URL, board slug and flow slug. Repour computes this from the current source and ignores any incoming digest. Retries preserve local edits. |
| Step (`FlowStep` in code) | `item_id` | String referencing a `save` item on the board |
| Step | `caption`, `interaction`, `screen_name` | Strings, default `""` |

### Swatch, StyleGuide and Exif

| Schema | Field | Type, default and meaning |
| --- | --- | --- |
| Swatch | `hex` | String, sRGB color in `#rrggbb` form |
| Swatch | `l`, `a`, `b` | Numbers, OkLab coordinates |
| Swatch | `weight` | Number, relative weight of the swatch |
| StyleGuide | `colors`, `fonts`, `type_scale`, `radii`, `spacing` | `string[]`, default `[]` for each field |
| StyleGuide | `shadows` | `string[]`, default `[]`, omitted if empty |
| Exif | `make`, `model`, `lens`, `taken_at` | Strings, default `""`, omitted if empty. `taken_at` holds camera-supplied timestamp text. |
| Exif | `focal_mm`, `aperture` | Optional numbers, focal length in millimeters and aperture f-number |
| Exif | `iso` | Optional `uint64` |

### Embed

| Field | Type and meaning |
| --- | --- |
| `version`, `type`, `provider_name` | Strings with fixed values `"1.0"`, `"rich"`, `"Pour"` |
| `provider_url` | String, node origin |
| `title` | String, board or flow title |
| `author_name` | String, node display name, otherwise `@handle` or `Pour` |
| `width`, `height` | `uint64`, fixed at 960 and 640 |
| `thumbnail_url` | String, absolute board `/b/<slug>/og.png` URL even for flow embeds |
| `thumbnail_width`, `thumbnail_height` | `uint64`, fixed at 1200 and 630 |
| `html` | String containing one lazy-loading iframe with the 960 × 640 dimensions and the embed URL |

## Registry and handle ownership

The registry stores handle reservations, public metadata and preview URLs. Creators host their originals and previews on their nodes, and clients fetch media directly from those nodes. A claimable handle is a slug of 3–24 characters. The registry accepts a single leading `@` on input and stores the bare handle. Reserved names are `admin`, `root`, `api`, `pour`, `help`, `support`, `discover`, `claim`, `registry`, `settings`, `login`, `system`, `www`, `official`, `security`, `staff` and `wlkr`.

| Method and path | Request | HTTP 200 response |
| --- | --- | --- |
| `GET /api/handles/check?name=<handle>` | Query parameter `name`, optional Bearer | `handle` (input string), `available` (boolean), `taken` (true for an existing reservation), `reason` (string, empty when available). Invalid and reserved names have both flags false. Without a query this path looks up the profile for `@check`. |
| `POST /api/handles/claim` | Bearer and JSON `{"handle":"example"}` | `handle`, `claim_token` (64 lowercase hex characters), `changed` and `verified`. A repeat by the owning account returns the existing challenge. The optional `node_url` field does not set the listing URL on claim. |
| `POST /api/handles/verify` | Bearer and JSON with `handle` and `node_url` | Verified registry profile, with `changed` indicating whether reindexing changed the account record |
| `POST /api/handles/refresh` | Bearer and JSON with `handle`. An optional nonempty `node_url` must match the stored origin. | Updated verified registry profile |
| `GET /api/handles/<handle>` | Handle in the path | Stored registry profile with `changed: false`. An unverified reservation has `verified: false`, an empty `node_url` and an empty `boards` array. |
| `GET /api/discover` | Optional `tag`, `color`, `kind`, `sort` and `q` query parameters | `{"changed":false,"dry_run":false,"boards":[...]}`. Only verified entries appear. |
| `GET /api/discover?items=1&q=<query>` | Required `q`. The usual board filters and sort still apply. | Same envelope with `item_search: true` and matching saves in `boards[].items`. Includes `truncated: true` when a limit cuts coverage. |
| `POST /api/reports` | JSON notice for one currently indexed public image | HTTP 201 with `status: "received"` and a receipt `id`. |
| `GET /api/discover?items=1&page=1` | Optional `q`, `tag`, `color`, `mood`, `kind`, `sort`, `seed` and `like` | A page of public images grouped in `boards[].items`, with `page`, `page_size` and `total`. |
| `GET /api/config` | None | `{"clerk_publishable_key":"..."}`. The value is empty in development mode. |
| `GET /`, `/claim`, `/claim/` | None | HTML handle claim page |
| `GET /@<handle>`, `/u/<handle>` | Handle in the path | HTML claim and profile viewer. For a verified handle, share metadata uses its node origin and profile card. An unknown handle still serves the claim page with HTTP 200. |
| `GET /og.png` | None | 1200 × 630 PNG share card for the registry. Reserved profiles link to this image when `POUR_PUBLIC_ORIGIN` is set. |
| `GET /discover` | None | HTML discovery page |

The registry uses same-origin API requests. It omits `Access-Control-Allow-Origin` and `Access-Control-Allow-Credentials` and sets `X-Content-Type-Options: nosniff` on application responses. Successful handle availability checks, claims, verifications and refreshes carry `Cache-Control: no-store`.

Registry profiles have `handle`, `node_url` and `display_name` strings, `verified` and `changed` booleans, and a `boards` array of listings. `domain_alias`, `bio` and `website` are omitted when empty. `pinned_boards` is a string array omitted when empty. The optional boolean `sheets` is copied from the verified node manifest during verification and refresh. Lookup and discovery do not return the ownership challenge.

A listing carries `handle`, `node_url`, `slug`, `title` and `description` strings, with `domain_alias` and `bio` omitted when empty. Each listing also carries the manifest's optional `sheets` boolean, including in `/api/discover`. When true, the node advertises board contact sheets at `/b/<slug>/sheet.png`. `tags`, `kinds` and `thumbnails` are string arrays. `palette` is a `Swatch[]`. `item_count`, `flow_count`, `updated_at` and `repours` are `uint64`. The index uses the node's `updated_at` for each listing, adds `flow` to `kinds` when a board has flows, and includes up to six thumbnail URLs with the cover first when it has a thumbnail. It merges board and flow tags and stops adding item tags once the list reaches 256. It collects up to 256 distinct-enough, positive-weight colors, accepting a new swatch when its nearest OkLab distance is greater than 0.01.

The optional `thumbnail_ids` array identifies the items in `thumbnails`, in the same order. Two items with different IDs can have the same preview URL. If the IDs are absent, older listings use the first 16 characters of each file hash. Skip misaligned previews and use the board manifest for the full list of items.

Discovery matches exact board `tag` and `kind` values. `color` is a percent-encoded `#rrggbb` matched within OkLab distance 0.14 of the board palette. In board mode, `q` is a case-insensitive ASCII substring over the handle, domain alias, bio, title, description and tags. Results sort by descending repour count, then descending `updated_at`. `sort=recent` sorts only by descending `updated_at`. Discovery computes repour counts from stored external item attributions by source origin and board slug.

The owner places the returned `claim_token` in the node's `/.well-known/pour.json`, then calls verify with the origin. The registry requires the manifest to decode with protocol 1 and match the reserved handle, normalized origin and challenge exactly. It checks profile fields, including a 280-byte bio limit, valid pinned slugs and a full HTTP(S) website URL when present. It fetches each listed board, checks that its slug matches and that it is public, and rejects duplicate boards. The limits are 100 public boards, 8,000,000 bytes per fetched JSON document, and 32,000,000 aggregate bytes of board JSON. Before fetching each board, the registry stops if at least 12 seconds have elapsed since verification started.

A successful refresh replaces both indices. Publish changes at the creator origin before refreshing. Removing a save from its public board or taking the board out of the public manifest removes the corresponding hits on the next successful refresh. A failed refresh leaves the previous metadata available from lookup and discovery. `pour registry refresh --all` reports nodes it cannot reindex under `skipped`.

Production writes use an active Clerk session through `Authorization: Bearer <session>`. Loopback development supports `dev-` Bearer sessions when Clerk settings are unset. The reference registry accepts Bearer values of 20–16,384 bytes. Its HTTP listener returns a plain-text HTTP 413 when the request body exceeds 16,384 bytes. Handled application errors include 400 `usage`, 401 `unauthorized` for a missing or out-of-length Bearer value, 403 `refused` for invalid sessions or rejected verification, 404 `not-found` for a missing reservation, 409 `taken` for another account's reservation, 429 `rate-limited` with `Retry-After` in seconds, and 500 for internal failures.

Check and write operations have separate rate buckets per endpoint. The client bucket is shared by direct traffic. A registry bound to loopback with `POUR_TRUST_PROXY=1` keys it to the final comma-separated field of `X-Forwarded-For` when that field is a valid IP address. Check allows a burst of 30 per client key and replenishes one request every 500 ms. Each write allows a burst of 12 and replenishes one every 5 seconds. The authenticated subject bucket also applies to writes and to checks with a Bearer token. It allows a burst of 20 with 500 ms replenishment for check, or a burst of 6 with 10-second replenishment for each write.

### Public item search

Pour 0.4 adds item search to the registry while keeping node protocol v1. Existing registry records still appear in board discovery. Verify or refresh a node to populate its item index from its current public board JSON. Older protocol-v1 nodes can supply that metadata. Clients should check `item_search: true` before interpreting the response as saves. An older registry may return ordinary board listings for the same request.

To browse without a query, start at `page=1`. The registry returns up to 100 distinct images per page grouped by board, omitting cover thumbnails and board palettes. Flatten the items with their board context and sort each page by ascending zero-based `rank`. On older registries without a rank, read across boards one row at a time. Stop when `page * page_size >= total`. A changing registry can move results across pages, so clients should deduplicate by hash as they append. A registry without paging support will omit `page`.

Pass a fresh `seed` (a lowercase slug up to 64 bytes) once per visit and reuse it on each page to reproduce a mix against the same catalogue. For an unfiltered visit, the registry interleaves contemporary design, other recent styles, graphic design and the rest of the catalogue when at least four boards are tagged contemporary and at least four others are available. It rotates the starting group and skips empty groups as visitors scroll. A public image’s 64-character lowercase SHA-256 in `like` selects nearby images and returns the original listing with that single image as `anchor`. Studio editions can supply a precomputed visual index. Other public images use shared metadata. Clients can privately reorder results using their own saved items and follows. The HTTP protocol has no taste profile or private-library parameter.

When present, retain `source_url`, `author`, `created_at` and `rights` on an indexed save. The optional `rights` object records the license label in `license`, an HTTPS `license_url`, attribution text in `credit`, the supplying collection in `provider` and derivative information in `changes`. Keep the original creator’s byline even when another node republishes a work. Node verification proves control of the published origin. The creator or collection supplies the reuse terms.

To send a notice, post JSON with `handle` (without @), `board_slug`, `item_id`, full `hash`, `reason`, `details` and `contact`. Choose `copyright`, `credit`, `safety` or `other`. Include the correction or original work for rights and credit notices. Use up to 4,096 bytes of detail and 320 bytes for an optional one-line reply address. Send an empty string for unused fields. The registry checks the current public reference. The receipt confirms submission only. Operators review reports privately on the registry machine. See [withdrawal and restoration](curation.md#withdraw-or-restore-a-work).

On a page, `tag` matches the board’s own tags or the individual save’s tags. `color` matches any of the first eight indexed swatches within an OkLab distance of 0.09. Encode the leading # as `%23`. `mood` checks the dominant swatch for `warm`, `cool`, `light`, `dark`, `vivid` or `muted`. Older entries without indexed colors use the board palette until the node refreshes.

A supplied item query requires 1–16 whitespace-separated terms in at most 256 UTF-8 bytes. Every term must match a case-insensitive substring in the save's title, caption or tags, its flow title, app name, flow tags, screen name or step caption, or its board slug, title, tags, creator handle, domain alias or display name. The index includes only `kind: "save"` items from regular public boards. Search reads descriptive metadata without fetching media. When a title, caption, app name or screen name consists of an HTTP(S) URL, the search projection omits that text.

Each `boards[].items[]` entry carries `id`, `hash`, `kind`, `title`, `caption`, `width`, `height`, `mime` and `tags`. Use the enclosing listing's `node_url`, `handle` and `slug` with the item's ID and hash. Read that node's board JSON for full attribution and use its `/thumbs/<hash>` and `/blobs/<hash>` for media. Unpaged HTTP responses keep the ordinary board cover thumbnails in the listing. `pour discover --items` derives the returned `thumbnails` and `thumbnail_ids` from the matched saves.

Item search returns up to 100 saves across all boards and less than 8,000,000 bytes of JSON. The search index has an 8,000,000-byte metadata budget per node, a 32,768-byte record limit per save and a 4,096-byte flow-label limit per save. Boards above 10,000 items or 1,024 flows have no indexed saves. When limits cut coverage in the queried boards or response, `truncated: true` indicates that some saves or labels may be missing.

## Following, mirroring and auditing

`pour follow @handle` resolves a verified registry profile. `pour follow @gallery.example` opens `https://gallery.example` directly. A domain alias is a lowercase dotted DNS hostname of up to 253 characters, with labels of up to 63 characters, internal hyphens allowed and no underscores. Its last label must contain a letter and the full name must not parse as an IP address. Registry listings provide `domain_alias` for verified HTTPS origins that have this form without an explicit port. Clients can also follow an origin directly. For a direct origin whose manifest has no handle, Pour uses `node-` followed by the first 16 hexadecimal characters of the SHA-256 of the origin string.

The reference fetcher accepts public HTTPS on port 443 with a public IPv4 DNS result and permits HTTP loopback for local peer development. It fetches the requested path on that origin, requires HTTP 200 and does not follow redirects. Registry ownership fetches permit loopback only in development mode. A public registry cannot direct a resolving client to a loopback peer.

A registry can host a node at its own origin followed by exactly `/nodes/<handle>`. The verified registry profile and the node manifest must both identify that handle and the same full base URL. Append node paths to this base, including `/.well-known/pour.json` and `/og.png`. Direct origins and ownership verification still require a root URL.

The peer reader accepts at most 512 unique board slugs per manifest and 10,000 items per board. It fetches JSON documents up to 8,000,000 bytes each. It validates public board slugs, item IDs and hashes, allowed media types, cover references and flow step references. A sync accepts up to 128,000,000 bytes of re-encoded metadata and up to 50,000 unique media hashes per peer. It keeps validated previews as `thumbs/<hash>.png` under `$POUR_HOME/following/<handle>/`, alongside `manifest.json`, `boards/<slug>.json` and `peer.json`. Previews must decode as PNGs within an 8,000,000-pixel cap. Each preview is limited to 8,000,000 bytes and the preview cache is limited to 256,000,000 bytes per peer. The client verifies `thumb_sha256` when present.

`pour follow --mirror` and `pour sync --mirror` enable mirroring and fetch the full-size blobs. The setting persists in the peer's sync record. Later syncs can reuse cached originals that still match their expected SHA-256. Originals are stored under `blobs/<hash>.<ext>` in the peer folder, once per unique hash, including style guide originals. Each original must match the SHA-256 advertised in `Item.hash`. The original limits are 32,000,000 bytes per blob and 256,000,000 bytes per peer, separate from the preview limit. The reference writer derives paths from validated identifiers and rejects unexpected file types and symlinks in the cache. A successful sync installs the staged peer cache. A failed sync leaves the previous board and media cache in place.

`pour following --status --json` reports `peers` with `handle`, `node_url`, `synced_at` (last successful sync, in Unix milliseconds), `boards`, `items`, `mirror`, `mirrored_blobs`, `mirrored_bytes` and `last_error`. An empty `last_error` is the normal success value. Status counts cached files and bytes. Use the board hashes to reverify their contents offline. Cached boards and media can be read without the source node. Repour fetches its originals from the live source and checks their SHA-256 before ingestion.

To copy a search result, use `pour repour "@handle/board/$ITEM_ID" --hash "$ITEM_HASH" --require-private --json` against the same registry used for discovery. For a short handle, the hash guard resolves the current registry listing, then checks the live board, item ID, save kind and expected hash before copying. A removed item or a changed hash fails the copy. With no `--into`, the destination is Inbox.

`pour verify-node <url-or-@handle> --json` checks the node manifest and each listed board. It samples up to eight unique originals, with a 32,000,000-byte limit per original, and checks their SHA-256. It checks samples' corresponding previews where applicable, parses `/feed.xml` for a well-formed `feed` root, and decodes `/og.png` as PNG. The feed and OG PNG each have an 8,000,000-byte fetch limit, and the PNG also has an 8,000,000-pixel cap. The audit yields `ok`, `boards`, `checked_blobs`, `checked_thumbs`, `checked_thumb_hashes` and `issues`. Inspect `ok` to determine whether the audit passed.

### Exact flow references

`pour public-flows @handle/board --json` reads public board metadata and lists flows with 1–128 visual steps. Each gets a `revision`. Form one UTF-8 row per step as `item_id:hash:name_bytes:screen_name:caption_bytes:caption:interaction_bytes:interaction`. Count bytes for each annotation and use empty strings for missing values. Preserve the text as given. Join the rows with LF and no final LF, then compute the SHA-256 digest. The flow title and app label are separate display metadata.

A version 1 browser Saved export uses `kind: "flow"`, `flow_slug` and `hash` for a flow reference. The `hash` holds the sequence revision. If `steps` is present, the offline import preview checks it against the revision. Apply checks the verified creator origin and current flow revision before fetching the selected originals. See the [Saved workflow](workflows.md#keep-and-share-one-public-flow).

## Starter Pack

A Starter Pack is a local UTF-8 JSON document of at most 1,000,000 bytes (1 MB). It lists 1–50 peers in follow order. A peer handle is a bare slug or a domain alias as described above. Handles must be unique across the pack. Each `node_url` is a node origin accepted by the peer fetcher. A domain alias must match its HTTPS origin. Peer `display_name` and `bio` default to empty strings. `curator` is the pack creator's local handle, which may be empty.

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "Pour Starter Pack v1",
  "type": "object",
  "additionalProperties": false,
  "required": ["format", "version", "title", "description", "curator", "created_at", "nodes"],
  "properties": {
    "format": { "const": "pour-starter-pack" },
    "version": { "const": 1 },
    "title": { "type": "string", "pattern": "\\S" },
    "description": { "type": "string" },
    "curator": { "type": "string" },
    "created_at": { "type": "integer", "minimum": 0, "maximum": 18446744073709551615 },
    "nodes": {
      "type": "array",
      "minItems": 1,
      "maxItems": 50,
      "items": {
        "type": "object",
        "additionalProperties": false,
        "required": ["handle", "node_url"],
        "properties": {
          "handle": { "type": "string", "minLength": 1 },
          "node_url": { "type": "string", "format": "uri" },
          "display_name": { "type": "string", "default": "" },
          "bio": { "type": "string", "default": "" }
        }
      }
    }
  }
}
```

The reader validates the whole document before contacting peers. It follows each origin directly and checks the live manifest against the listed handle. A failed peer yields an error entry and following continues with the remaining peers. Previously cached boards remain available offline.

## Portable .pourpack archive

A version 1 bundle carries one regular board in a single-disk ZIP archive. The reader supports stored and deflated entries. Pour writes stored entries and places `manifest.json` first. The manifest is a UTF-8 JSON object of the form `{"version":1,"files":[{"path":"board.json","size":123,"sha256":"..."}]}`. Each member record names the relative ZIP path, the uncompressed byte length and the SHA-256 of those uncompressed bytes. The manifest lists every other member and excludes itself. The reference reader regenerates and checks the list, including its order.

| Manifest order | Required members |
| --- | --- |
| 1 | `board.json`, UTF-8 board JSON |
| 2 | `flows/<flow-slug>.json` for each embedded flow, in board order. The bytes must exactly match the reference encoder's compact Flow JSON in schema order (`id`, `slug`, `title`, `app_name`, `tags`, `steps`, then `source_digest` when nonempty). Step fields are encoded in order `item_id`, `caption`, `interaction`, `screen_name`. Include the default fields. |
| 3 | Optional `design.md`, UTF-8 |
| 4 | For the first occurrence of each distinct file hash in board order, `blobs/<first-two-hash-characters>/<hash>.<ext>`, then `thumbs/<hash>_400.png` and `thumbs/<hash>_960.png` in that order. Omit both previews for a style guide. |

Original bytes must hash to `Item.hash`. A style guide blob must decode to the same `StyleGuide` as the item's embedded object. Previews must probe as PNGs of their declared width under the 16,000,000-pixel cap. Their archive checksums come from the manifest.

The reader allows only regular file members and rejects unexpected members, links, directory entries, absolute paths, paths over 256 bytes and paths containing `..`, a backslash or a colon. Limits are 8,192 ZIP entries including the manifest, 264,000,000 bytes for the ZIP file, 256,000,000 inflated bytes in total and 128,000,000 bytes per member. The manifest is limited to 4,000,000 bytes, board and flow JSON to 16,000,000 bytes each, and `design.md` to 8,000,000 bytes. The board may have at most 8,192 items and flows combined, and 50,000 flow steps in total, subject to the ZIP entry limit.

`pour bundle create BOARD --out FILE.pourpack` writes an archive. `pour bundle import FILE.pourpack [--into SLUG]` validates it and can install the board under a different slug. Imported boards are private with empty `owner` and `node_url`. The importer rewrites each flow ID to match the destination slug.
