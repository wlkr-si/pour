# Security and deployment

Pour trusts the local OS account and the clients it authorizes. Treat downloaded boards, media, page content and archives as untrusted inputs. A public node serves selected library content. The registry holds handle reservations and discovery metadata. Run these services under separate identities with separate state directories.

The local proof records from 2026-12-26 show refusals for altered originals and previews, traversal paths, links, extra members and missing members. The registry returned 429 with retry delays for both client and subject limits. The benchmark also restored a 50-item board into an empty library. Live Clerk sign-in, TLS termination and public deployment remain unverified here.

## Protect the local library

- `pour init` creates the library and its initial subdirectories with mode `0700`. Check ownership and permissions when reusing or restoring existing directories. Keep the library outside web roots and shared writable folders. Use encrypted storage and protect backups.
- The daemon’s `run/pour.sock` and Rune’s Unix inspector and update sockets use `0600`. They grant control to processes running as the owner. Keep them local. Give stdio MCP access only to trusted clients that may read files and change the library.
- `pour serve` defaults to loopback on port 4190. Clipper routes are disabled with `--public`. On loopback they check the Host and allow absent, loopback or Chromium extension origins. Requests other than preflight require a bearer token. The server generates 32 random bytes, creates `clipper.token` with mode `0600`, and checks for a regular file, private permissions and 64 lowercase hexadecimal characters.
- The [Manifest V3 extension](../clipper/manifest.json) uses `activeTab`, `contextMenus`, `scripting` and `storage`, with host permission for HTTP on 127.0.0.1. Its [service worker](../clipper/background.js) sets local storage to `TRUSTED_CONTEXTS` so content scripts cannot read the stored token. The worker sends the token to the configured loopback port, omits cookies and rejects redirects on API calls. Keep the browser profile private. Review screenshots, page URLs and selected text before publishing.
- The [inline SVG harvester](../clipper/content.js) serializes a sanitized clone. It keeps elements in the SVG namespace and drops scripts, foreign objects, embedded documents, stylesheets and animation elements. It strips event handlers, source attributes and unexpected namespaces. Link attributes accept local fragments only. CSS URL values are stripped from inline styles and allowed in other attributes only as a single local fragment reference. The filter also rejects CSS image functions, expressions, JavaScript URLs, escapes and comments.

See [initialization](../engine/lib.blood), [daemon](../engine/daemon.blood), [clipper API](../engine/clipper.blood) and [HTTP routing](../engine/node.blood).

## Import, merge and recovery

A [Pour bundle](../engine/bundle.blood) is a ZIP containing originals, previews and potentially sensitive notes, source URLs and design text. SHA-256 checks integrity. Anyone creating an archive can generate its manifest, so confirm its source separately.

1. The reader accepts regular members and rejects absolute paths, traversal markers, backslashes, colons and paths over 256 bytes. Limits include 8,192 entries, 264 MB of archive bytes, 256 MB inflated and 128 MB per member. The manifest, board and optional design text have 4, 16 and 8 MB limits respectively.
2. Pour derives the expected files from the board, validates item identities, supported media types, flow references and preview format and width, then compares the complete version-1 manifest, sizes and SHA-256 digests. Each original must match its content address. The engine reads expected members directly and never expands arbitrary ZIP paths into the library.
3. [Installation and merge](../engine/merge.blood) check directory and file types with `lstat`, use bounded no-follow reads for transfer files and check existing original blobs against their hashes. New boards start private. Pour writes missing assets first, stages new board files in a private directory, then renames the directory into place and refreshes SQLite. An ordinary import refuses a different existing board.
4. Preview a merge with `pour merge OTHER_LIBRARY --dry-run --json`. Existing boards retain their visibility, local item edits and design text. Review a public destination before merging because additions can become public immediately. Multi-board merges preflight the set and apply one board at a time. Existing boards use individual atomic file writes. An interruption can leave completed boards or extra media behind. Back up first and use `pour reindex` to rebuild the derived index if needed.

[Delete and restore](../engine/library.blood) use trash records. Restore related screen deletions in reverse order. Pour checks for intervening flow changes. Purging trash requires `--yes` and can leave shared originals and previews on disk. Purge removes recovery records and does not guarantee garbage collection or secure erasure. Account separately for retained media, exports, caches and backups when planning deletion.

[Board snapshot restore](../engine/snapshot.blood) checks each referenced original against its content-addressed SHA-256 before it changes the board. It refuses missing or damaged originals and saves the current board as a pre-restore snapshot when replacing it. [Garbage collection](../engine/inventory.blood) counts snapshot references alongside live and trashed records and refuses to delete if it cannot establish the full set of references.

[Library backups](../engine/backup.blood) use a versioned `.pourbackup` ZIP containing live boards, snapshots and their original blobs, along with configuration and available history. Creation excludes `clipper.token` and empties `claim_token` in the archived `pour.json`. Treat the archive as private library data.

- Verification enforces the complete sorted manifest, exact member sizes and SHA-256 digests, and checks that original blobs match their content addresses. It rejects unexpected member paths and ZIP external attributes that identify symlinks, other non-regular entries, directories or reparse points. Manifest hashes check integrity. Establish the sender's identity separately.
- Restore verifies the archive first and accepts a new directory or an existing empty directory. It writes verified members into a private sibling directory, rebuilds previews and the index, runs `pour doctor`, rechecks the destination and atomically renames the staged directory into place.

[Atom and RSS import](../engine/import.blood) reads a local feed as editorial notes with HTTP(S) source links. It imports local image enclosures from relative paths under the feed's directory, rejects traversal and symlinks, and skips HTTP(S) enclosures without fetching them.

## Publish deliberately

The [node and static exporter](../engine/node.blood) include only public boards in the manifest, profile, feed and Taste Cards. Private and unlisted board routes return 404 on the live node. An original or thumbnail remains public while any public board references it. Review originals, metadata, flow captions and any `design.md` before publishing. A later visibility change cannot recall copies or flush a year of immutable media caching.

The running node's [`/oembed.json` endpoint](../engine/node.blood) builds URLs from the configured canonical node origin. When no origin is configured, it accepts only an exact `localhost` or `127.0.0.1` Host matching the listener port. The endpoint accepts one board URL on that origin, checks its slug against the public board list and checks an optional flow slug against that board's flows before constructing the iframe from local metadata.

The server escapes text in fallback HTML. The [viewer](../web/pour.js) builds text with `textContent`, filters palette values and provides an HTTP(S) URL helper that excludes embedded credentials. Dynamic responses set `X-Content-Type-Options: nosniff`. Original blobs receive `Content-Security-Policy: sandbox; default-src 'none'`. This policy is scoped to blobs. Keep uploaded media separate from the registry’s sign-in origin.

The live node allows credential-free cross-origin GETs for public manifests, board JSON, design briefs, media, Atom, social cards, Taste Cards, contact sheets and oEmbed. Successful responses include `Access-Control-Allow-Origin: *` and omit `Access-Control-Allow-Credentials`. HTML pages and `/api/*` are outside this wildcard policy. Untrusted web origins get HTTP 403 on the loopback API, including Clipper preflights. An allowed read or write without a valid token gets HTTP 401. An allowed Chromium extension origin receives its exact origin in the API response.

Static export writes `_headers` with wildcard CORS for manifests, profiles, board files, blobs and thumbnails. Verify that the host sends `Content-Security-Policy: sandbox; default-src 'none'` and `X-Content-Type-Options: nosniff` on `/blobs/*` and serves extensionless `/thumbs/*` as `image/png`. Configure equivalent rules on hosts that ignore this file.

The [creator Caddy site](../deploy/Caddyfile) returns an empty HTTP 404 for `/api/*` before proxying to `127.0.0.1:4190`. For `/blobs/*` and `/thumbs/*` it sets `Cache-Control: public, max-age=31536000, immutable` on HTTP 200, 206 and 304 responses. The registry Caddy site forwards its own API routes to `127.0.0.1:4191`. The registry application serves those routes without CORS headers.

## Discovery and reports

Personal sorting runs in the browser or local library. Public search terms, filters, the random session key and the selected image hash for similarity travel to the registry. The registry never needs the contents of a private board to rank a page. Saving in the browser uses local storage. Following a site or importing a reference contacts its publisher.

A verified publisher controls the registered node address. This check does not establish authorship or permission to reproduce an image. Keep the work’s source, maker, rights link, required credit and changes with it. Use [the curation guide](curation.md) to review an edition and handle disputes.

The gateway accepts rate-limited JSON notices at `POST /api/reports`. A reporter supplies a public reference and its image hash. Reports can contain personal contact details. Keep `reports/` and `moderation.json` in the private registry directory with restricted access and backups. Only the registry operator with local filesystem access can decide cases. An active hide applies by image hash or normalized source across the index and studio delivery, including cached edge files. Independently hosted nodes and existing downloads remain under their owners’ control.

## Production registry checklist

- [ ] Install Node 22 or newer and the locked adapter dependencies with `npm ci --prefix engine/clerk --ignore-scripts`. Protect the service environment file with owner-only permissions. Set `CLERK_PUBLISHABLE_KEY` and `CLERK_SECRET_KEY` for the same instance. Point `CLERK_JWKS_URL` at its HTTPS frontend JWKS endpoint and `POUR_REGISTRY` at the registry’s canonical HTTPS origin. Keep the secret key server-side and session tokens out of logs.
- [ ] Confirm the browser receives only the publishable key from `/api/config`. With all three Clerk variables empty, [authentication](../engine/auth.blood) uses development identities on loopback. Partial configuration is refused. A reverse proxy can expose a loopback listener, so retain the [registry unit’s](../deploy/systemd/pour-registry.service) startup checks and never proxy development auth.
- [ ] Verify sign-in and revocation in the intended Clerk instance. The [Node adapter](../engine/clerk/verify.mjs) reads the bearer token from stdin, selects an RSA signing key from the configured HTTPS JWKS, uses Clerk’s SDK for RS256 verification with the registry origin, checks issuer and session claims, and confirms an active session for the same user. The registry binds each reservation to that subject.
- [ ] Terminate public TLS at a maintained reverse proxy. Keep both upstreams on loopback. Enable `POUR_TRUST_PROXY=1` only where the trusted proxy controls the final client address. The [Caddy example](../deploy/Caddyfile) overwrites `X-Forwarded-For` with `{remote_host}` on the registry route. Confirm this represents the intended client if another proxy is upstream. Pour refuses trusted proxy mode with `--public`.
- [ ] Retain the separate `StateDirectory=pour-node` and `StateDirectory=pour-registry` settings. Both units set `DynamicUser=true`, `StateDirectoryMode=0700`, `UMask=0077`, `NoNewPrivileges=true`, `ProtectSystem=strict`, `ProtectHome=true`, `PrivateTmp=true`, `PrivateDevices=true`, `ProtectKernelTunables=true`, `ProtectKernelModules=true`, `ProtectControlGroups=true` and `RestrictSUIDSGID=true`. Verify the [node unit](../deploy/systemd/pour-node.service) serves only the intended public library.
- [ ] Keep edge limits in addition to Pour’s in-memory buckets. Exercise claim, verify and refresh on a controlled node before opening registration. Blood’s `std.crypto` and `pkg/tls` are pre-alpha. Keep identity verification in Clerk and TLS termination outside Blood. Review runtime and dependency updates before deployment.

### Registry fetches and rate limits

[Ownership verification](../engine/registry.blood) matches protocol, handle, origin and the public challenge in `/.well-known/pour.json`. The challenge demonstrates publication at that node. Account actions still require the owner’s session. Refresh rechecks the original verified origin. Changing origins requires verification. Verify and refresh copy the manifest's optional boolean `sheets` into the public handle profile and its discovery board records. Treat it as the node's advertised capability.

For production indexing, [node requests](../engine/auth.blood) require HTTPS on port 443, select a public IPv4 address and pin it for that curl request. They disable proxies, do not follow redirects and cap each document at 8 MB. Verification accepts at most 100 public boards and 32 MB of board metadata. Restrict service egress as a second layer. [Local saves from URLs](../engine/media.blood) use a separate HTTP(S) fetcher with size, time and redirect limits. Use trusted destinations for local operations. [Repour](../engine/peer.blood) checks the original against its advertised SHA-256.

[Offline peer mirrors](../engine/peer.blood) created with `pour follow --mirror` or refreshed with `pour sync --mirror` also pin each HTTPS request to a resolved public IPv4 address on port 443. Explicit loopback origins use `localhost` or `127.0.0.1`, pinned to `127.0.0.1`. Fetches bypass proxies, reject redirects and require HTTP 200. Mirrored originals are capped at 32 MB per file and 256 MB per peer. Pour checks each original's SHA-256 before writing it to the staging cache. Thumbnails use a separate budget and must be valid PNGs, with SHA-256 checked when the board advertises a thumbnail hash. The staged cache becomes available offline after the sync succeeds.

A [version 1 Starter Pack](protocol.md#starter-pack) is a local UTF-8 JSON file with `format: "pour-starter-pack"`, `version: 1`, up to 1,000,000 bytes and 1–50 peers, each with a distinct handle and a node origin. Review the listed origins before following, including in dry runs. Following contacts each origin directly, allows explicit loopback nodes and verifies the returned manifest against the pack's handle. A failed peer is reported individually and other peers can still be cached. Before sharing a pack, review the public profile fields and any local node addresses it includes.

[Rate limits](../engine/limits.blood) apply per operation. The client bucket runs before authentication. Authenticated checks and all writes also consume a subject token.

| Route under `/api/handles/` | Client burst | Client refill | Subject burst | Subject refill |
| --- | ---: | ---: | ---: | ---: |
| `check` | 30 | 1 per 0.5 s | 20 | 1 per 0.5 s |
| `claim`, `verify`, `refresh` individually | 12 | 1 per 5 s | 6 | 1 per 10 s |

With proxy trust enabled, the final parsed `X-Forwarded-For` address identifies the client. Direct connections and missing or invalid addresses share a fallback bucket. A refusal returns HTTP 429 with `Retry-After` in seconds and `Cache-Control: no-store`. Each process holds its own counters and restarting clears them.
