# Publish a Pour library

Choose a dedicated HTTPS origin for your creator node. The node serves published boards, their originals, captions and source URLs. Private and unlisted boards stay out of the public routes and static export. Review the originals, metadata and flow captions before publishing. For a local handoff, see [Export files for sharing](#export-files-for-sharing).

The installer supports the published Apple silicon Mac and x86-64 Linux archives.

```sh
curl -fsSL https://pour.sh/install | sh
export PATH="$HOME/.local/bin:$PATH"
```

The installer verifies the archive against the release's SHA-256 manifest before switching the active release. Set `POUR_VERSION` in the installer process to select a GitHub release tag.

## Choose what to share on a Mac

Open the board and choose **Share → Review for publishing**. Review every image, note, link and flow. Check for private details in the originals, including embedded metadata. **Publish this board** changes the board’s visibility in the local library. If you already serve this library, people can see it and later edits immediately. Otherwise, choose a hosting method below.

**Export this board as a static site** builds a folder for the selected public board. **Export all public boards as a static site** includes every public board in that library. Use **Save As** to put the folder where you want, and **Show in Finder** to inspect it. Upload only the site folder. Keep your source library private.

To stop sharing, choose **Make private…**, review the change and confirm. A live node stops serving the board. For a static site, replace the deployment and remove old files from the host. Then [refresh the registry](#claim-and-refresh-a-handle) to remove the board and its saves from Discover. Files still referenced by public boards remain public. Copies already cached or downloaded can remain.

## 1. Run a creator node

Use a separate publishing library, replace the example hostname with your own and add the boards you want to share. This example uses a local image at `./reference.png`.

```sh
export POUR_HOME="$HOME/.pour-publisher"
pour init --handle gallery --node-url https://node.example.com
pour board create studio --title "Studio references"
pour save ./reference.png --board studio
pour board publish studio --visibility public
pour profile --bio "A collection of material and type studies." --website https://example.com --pin-boards studio
pour serve --port 4190
```

Preview at `http://127.0.0.1:4190/`. The manifest at `/.well-known/pour.json` and the profile at `/profile.json` carry your bio, website and public pinned boards.

### systemd and Caddy

On the Linux server, use a Pour source checkout matching the installed release. Stop the foreground preview before starting the service on the same port. For the first install, seed the service's state directory from the publishing library.

```sh
sudo install -d -m 0755 /usr/local/share/pour
sudo cp -R "$HOME/.local/pour/current/." /usr/local/share/pour/
sudo install -d -m 0700 /var/lib/private /var/lib/private/pour-node
sudo cp -R "${POUR_HOME:-$HOME/.pour-publisher}/." /var/lib/private/pour-node/
sudo install -m 0644 deploy/systemd/pour-node.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now pour-node
```

The [node unit](../deploy/systemd/pour-node.service) sets `DynamicUser=true`, `StateDirectory=pour-node`, `StateDirectoryMode=0700` and `POUR_HOME=/var/lib/pour-node`. Keep the release layout intact with `web/`, `engine/` and `recipes/` beside `bin/`. Keep the publishing library's originals and `thumbs/<sha256>_400.png` files with the board data. The live server generates gallery previews from those PNGs. Restart the service after installing a newer release. See the [served web assets](architecture.md#clients-and-assets) and [systemd hardening settings](security.md#production-registry-checklist).

Copy the creator block from [the Caddyfile](../deploy/Caddyfile) and set its hostname. Point DNS at the server and allow inbound TCP 80 and 443 for Caddy. The service binds to `127.0.0.1:4190`. Caddy terminates HTTPS, enables zstd and gzip, and returns an empty HTTP 404 for `/api/*` before proxying. It sets `Cache-Control: public, max-age=31536000, immutable` on HTTP 200, 206 and 304 responses under `/blobs/*`, `/thumbs/*` and `/previews/*`. The node supplies `X-Content-Type-Options: nosniff` and applies `Content-Security-Policy: sandbox; default-src 'none'` to originals.

Successful live GETs for public manifests, board data, media, Atom, social cards, contact sheets, Taste Cards and oEmbed return `Access-Control-Allow-Origin: *` without `Access-Control-Allow-Credentials`. Keep the [Clipper](clipper.md) on a separate local library listener. Its loopback API checks Host and origin and requires the local bearer token for reads and writes.

```sh
sudo caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile
sudo systemctl reload caddy
curl -fsS -D - -o /dev/null -H 'Origin: https://reader.example.com' https://node.example.com/.well-known/pour.json
curl -sS -o /dev/null -w '%{http_code}\n' https://node.example.com/api/boards
curl -fsS https://node.example.com/profile.json
journalctl -u pour-node -n 30
```

Check for the wildcard header on the manifest and 404 on the API request. Public board pages advertise live oEmbed, which takes a full public board URL. A live node also serves board contact sheets.

```sh
curl -fsSG --data-urlencode 'url=https://node.example.com/b/studio/' https://node.example.com/oembed.json
curl -fsS https://node.example.com/b/studio/sheet.png -o studio.png
```

## 2. Deploy a static node

Publish the boards and set the profile in the publishing library first. Export into a new or empty directory. To publish only the `studio` board, check that the preview returns `"board":"studio"` and `"boards":["studio"]` before continuing.

```sh
pour export --static public --board studio --strip-exif --with-sheets --dry-run --json
pour export --static public --board studio --strip-exif --with-sheets --json
```

Omit `--board studio` from both commands to include all public boards.

`--strip-exif` clears camera fields in board records, removes JPEG APP1 and APP13 metadata from exported copies and recalculates affected hashes. `--with-sheets` writes board contact sheets at `/b/<board>/sheet.png` and board Taste Cards at `/b/<board>/taste.png`. It writes `/taste.png` when the export has at least one public board and advertises `"sheets": true` in `/.well-known/pour.json`. Static nodes serve those files directly. oEmbed requires a live node.

Deploy the complete export at the site root, including `.well-known/pour.json`, `thumbs/`, any JPEGs under `previews/` and both files under `styles/`. Serve the JPEGs as `image/jpeg`. The site's HTTPS origin must match the library's `--node-url`. The export's `_headers` file supplies wildcard CORS for manifests, profiles, board files, blobs and thumbnails, sets PNG content type on thumbnails and applies security headers to blobs. Configure a content type for each extensionless original based on the item's `mime`. Check the deployed responses and configure equivalent headers where the host ignores `_headers`.

- **GitHub Pages.** Put a separate, public-only Pour library in `library/` of the publishing repository. Copy [the workflow](../deploy/github-pages/pour-publish.yml) to `.github/workflows/pour-publish.yml` and set **Settings → Pages → Source** to **GitHub Actions**. Use a root user or organization site or a custom domain so the protocol's root-relative paths resolve. Run **Publish Pour node** from **Actions**. Set the optional repository variable `POUR_VERSION` to pin the CLI release.
- **Cloudflare Pages.** Create a Pages Direct Upload project, keep `_headers` in the export and deploy with `npx wrangler pages deploy public --project-name pour-library`.

Fetch the deployed manifest and contact sheet. From a separate reader library, follow by direct URL. Re-export and redeploy to publish updates.

```sh
curl -fsS https://node.example.com/.well-known/pour.json
curl -fsS https://node.example.com/b/studio/sheet.png -o studio.png
POUR_HOME="$HOME/.pour-reader" pour init
POUR_HOME="$HOME/.pour-reader" pour follow https://node.example.com --mirror --json
```

## 3. Run the handle registry

The registry resolves handles and indexes metadata for verified public boards and their saves. The creator node hosts the originals and previews. Use a separate service and state directory, and configure a production Clerk instance for the registry origin. Copy the installed release to `/usr/local/share/pour/` as above. With Node.js 22 or newer on the service PATH, install the locked Clerk adapter dependencies.

```sh
sudo npm --prefix /usr/local/share/pour/engine/clerk ci --omit=dev --ignore-scripts
sudo install -d -m 0700 /etc/pour
sudoedit /etc/pour/registry.env
```

Fill in the values from the Clerk instance. Use its Frontend API HTTPS origin for the JWKS URL.

```ini
POUR_REGISTRY=https://pour.sh
CLERK_PUBLISHABLE_KEY=pk_live_REPLACE_ME
CLERK_SECRET_KEY=sk_live_REPLACE_ME
CLERK_JWKS_URL=https://clerk.example.com/.well-known/jwks.json
```

```sh
sudo chmod 0600 /etc/pour/registry.env
sudo install -m 0644 deploy/systemd/pour-registry.service /etc/systemd/system/
sudo install -m 0644 deploy/install.sh /usr/local/share/pour/install.sh
sudo systemctl daemon-reload
sudo systemctl enable --now pour-registry
```

The [registry unit](../deploy/systemd/pour-registry.service) sets `DynamicUser=true`, `StateDirectory=pour-registry`, `StateDirectoryMode=0700`, `POUR_HOME=/var/lib/pour-registry` and `POUR_TRUST_PROXY=1`. Its startup check requires nonempty `CLERK_PUBLISHABLE_KEY`, `CLERK_SECRET_KEY`, `CLERK_JWKS_URL` and `POUR_REGISTRY` from `/etc/pour/registry.env`. It binds to `127.0.0.1:4191`. Add the registry block from [the Caddyfile](../deploy/Caddyfile). It forwards the registry's `/api/*` routes and overwrites `X-Forwarded-For` with `{remote_host}` for rate limiting. Keep the backend port private. For a custom hostname, update the Caddy site, `POUR_REGISTRY` and Clerk origin together.

Validate and reload Caddy as for the creator node. Check `/api/config` for the Clerk publishable key, `/claim` for the claim page and `/@gallery` for the handle viewer. Caddy serves `/usr/local/share/pour/install.sh` at `/install` with `Content-Type: text/plain; charset=utf-8`. The service loads `engine/clerk/verify.mjs` from the release. To move it, set `POUR_CLERK_ADAPTER` in `/etc/pour/registry.env` and install its locked dependencies beside it. See the [production checklist](security.md#production-registry-checklist).

### Claim and refresh a handle

Set `POUR_REGISTRY` to the registry's HTTPS origin and provide an active Clerk session through `POUR_SESSION` for CLI requests. Run `pour init` first in a new creator library. Claim the handle, then put the returned `claim_token` into the creator library.

```sh
pour claim gallery --node-url https://node.example.com --json
pour init --handle gallery --node-url https://node.example.com --claim-token REPLACE_ME
```

Redeploy the static export or update the live node's state library. Verify the node once its public manifest has the challenge.

```sh
pour verify gallery --node-url https://node.example.com --json
```

The verified handle profile and its discovery entries copy the node manifest's optional `sheets` flag. When true, the listing advertises a contact sheet at `/b/<board>/sheet.png` on the creator's origin.

After publishing updates or withdrawing a board or save, refresh the listing and check Discover. With Pour 0.4, verification and refresh also index save titles, captions, tags and flow labels. Board discovery continues to work for existing listings. Refresh to add their saves to item results. The registry reads the existing protocol v1 board files.

```sh
pour registry refresh --json
curl -fsS "$POUR_REGISTRY/api/handles/gallery"
pour discover --items "gallery material" --json
```

After upgrading the registry, run these commands on the registry host with access to its state directory and the same Clerk environment as the service. Review `skipped` after each run.

```sh
POUR_HOME=/var/lib/pour-registry /usr/local/share/pour/bin/pour registry refresh --all --dry-run --json
POUR_HOME=/var/lib/pour-registry /usr/local/share/pour/bin/pour registry refresh --all --json
```

A successful refresh replaces both indices. A failed refresh keeps the last verified listing and search index.

## Export files for sharing

These commands write local handoff files with no node or registry setup. They can include private board content, so review the output before sharing.

```sh
pour export --single-file studio --out studio.html
pour export --pdf studio --out studio.pdf
pour export --svg studio --out studio.svg
pour deck studio --out studio-slides --format portrait
```

The HTML embeds previews, notes and flows and works offline. The PDF is a multi-page print lookbook. The SVG has editable text and shapes with embedded raster previews for Figma. The carousel is a directory of numbered PNG slides. See the [export options](cli.md#board-audits-and-offline-handoff) for supported themes, dry runs and replacement.

### UI Theme Specimen Card

Open **Palette → UI theme** or **Cmd+K → UI theme** in Rune to inspect a board before sharing its colors. To export locally without publishing the board, run these commands against the library that contains `studio`.

```sh
pour theme studio --json
pour theme studio --out studio-theme.png --theme dark --dry-run --json
pour theme studio --out studio-theme.png --theme dark
```

The report includes 11 semantic tokens and six WCAG AA text contrast checks per mode. The 1600 × 900 PNG shows Light and Dark together. The `--theme` option changes only the card background, which defaults to light. Use `--replace` to overwrite a card. The [MCP tool](cli.md#mcp-tools) `board_theme` accepts `board` and optional `out`, `theme`, `dry_run` and `replace`.

### Offline HTML slideshow

In Rune, choose **Share / Export → Slideshow HTML**. From the CLI, use `pour export BOARD --slideshow FILE.html [--theme dark|light] [--force]` to present a board without publishing it. Preview the slide count and file size before writing the file.

```sh
pour export studio --slideshow studio-talk.html --theme dark --dry-run --json
pour export studio --slideshow studio-talk.html --theme dark
```

The initial theme defaults to light. Add `--force` to replace an existing file. The presentation includes a cover, a palette, up to 24 board items and flow steps. The [MCP tool](cli.md#mcp-tools) `export_slideshow` accepts `board` and `out`, with optional `theme`, `dry_run` and `force`.

Open the HTML file directly in a browser. Press **←** for the previous slide or **→** or **Space** for the next. Press **G** for the grid overview, **T** to switch themes and **F** to toggle fullscreen. With JavaScript disabled, scroll vertically through the slides using the pure CSS scroll-snap layout.

Previews, styles and controls live in the file. A strict Content Security Policy blocks network requests and allows only embedded data images and inline styles and scripts. Anyone with the file can view the embedded material. Keep private presentations outside the public site directory.

## Back up and recover a library

Create the archive from the library you want to protect. Keep it outside the published site and restrict access. It contains private boards, their referenced originals, history and snapshots. The backup clears the ownership challenge and excludes the Clipper token, trash and followed peer cache. Back up registry state and its protected environment file separately.

```sh
umask 077
mkdir -p "$HOME/pour-backups"
archive="$HOME/pour-backups/studio.pourbackup"
restore_dir="$HOME/.pour-recovered"
pour backup create --out "$archive" --json
pour backup verify "$archive" --json
pour backup restore "$archive" --into "$restore_dir" --dry-run --json
pour backup restore "$archive" --into "$restore_dir" --json
POUR_HOME="$restore_dir" pour doctor --json
POUR_HOME="$restore_dir" pour board list --json
```

Verification checks archive member sizes, hashes and references to originals. Restore requires a new or empty directory and rebuilds thumbnails and the SQLite index. Inspect the restored boards before putting the recovered library into service. For a live node, stop the service before switching its state library and keep the previous copy until the public manifest, board JSON and media are confirmed on the new one. Restore the registry ownership challenge before verification or refresh. If you use the recovered library with Clipper, start a loopback server and pair with its new token.

## Capture webpages and run recipes

`pour clip-url` uses Node.js 22 or newer and Chrome or Chromium. The default adapter is `engine/capture.mjs` in the installed release. Set `POUR_CHROMIUM` to choose the executable or `POUR_CAPTURE_ADAPTER` to choose a different adapter script.

The CLI archive includes 23 bundled Psychoscript recipes under `$HOME/.local/pour/current/recipes/`. The macOS app bundle puts them in `Pour.app/Contents/Resources/recipes/`. See the [recipe guide](recipes.md) for inputs and formats, including `shadcn-theme.js`, `figma-variables.js` and `brand-kit-md.js`.

```sh
pour recipe studio "$HOME/.local/pour/current/recipes/contrast-audit.js" --out contrast.json
```

## Release assets

On each supported host, run `tools/release-archive --core --version RELEASE_TAG` from the matching checkout with Python 3 installed. The script defaults to `build/release/` and builds the CLI in a temporary directory. Set `POUR_BIN` to package an existing executable or use `--out DIR` for another destination. Use the same release tag on each host.

Each archive contains `bin/pour`, `web/`, `recipes/`, the capture and Clerk adapters, and the license. Omit `--core` to include the desktop app when a prebuilt window executable is available at `app/target/release/Pour` or the path in `POUR_WINDOW_BIN`.

The script writes `pour-<version>-<host>.tar.gz` and generates `SHA256SUMS.txt` from archives for that version already in the output directory. Collect the other platform archives in the final host's output directory before packaging there. Upload the archives for the platforms built from this release and the combined manifest to one [GitHub release](https://github.com/wlkr-si/pour/releases). Set `POUR_RELEASE_URL` to an HTTPS mirror or a loopback HTTP origin to exercise the installer with another release directory.

On macOS, use `POUR_SIGNED_APP=/path/to/Pour.app tools/release-archive --version vX.Y.Z` to package the already signed and stapled app. The version must match both the app and helper. The archive links `bin/pour` to that helper so window commands find Rune. Package the same app as `Pour-macOS-arm64.zip` with `ditto -c -k --keepParent --sequesterRsrc`, include its checksum in the final manifest, and verify the extracted app before publication. The web download at `/download/mac` resolves to this asset on the latest release.

For an isolated web deployment, `PORT` selects the gateway listener. `POUR_INTERNAL_PORT` selects the first of three consecutive loopback ports for the registry and two showcase sites, starting at 4191 by default. Choose a separate data directory and unused ports when rehearsing an upgrade.

### The public Pour showcase

Only the studio sites at `pour.sh`, `atelier.pour.sh` and `mono.pour.sh` use [the showcase proxy](../deploy/showcase.caddy). A personal site can use the standard Caddy setup above.

From a clean release checkout, run `POUR_BIN=/path/to/pour node deploy/edge-assets.mjs NEW_DIRECTORY` with the matching Linux binary and its media tools. It builds a fresh temporary library from the public examples and writes the selected site files, the Discover HTML, raster originals, compact previews and PNG thumbnails. The origin serves profiles, sign-in, publishing, search, SVG originals and file misses.

The Discover collection is optional studio content. Personal installs start with an empty library. The [catalog](../deploy/atlas.json) records each studio board, its image count, the SHA-256 of its `.pourpack` and a digest of its ordered saves. Keep the packs separately with the deployment backups. Each `SLUG.pourpack` includes the media, source links and credits for that board.

To install the collection for the first time, copy both studio nodes and their two registry records into a private, offline staging directory. Keep the original data tree for rollback. Use the same pack directory for both commands.

```sh
export POUR_BIN=/path/to/pour
node deploy/atlas.mjs STAGED_DATA PACK_DIRECTORY
node deploy/edge-assets.mjs NEW_DIRECTORY PACK_DIRECTORY
```

The importer checks the pack digests and studio identities, rejects existing slugs and duplicate sources or images, and publishes each board locally after a revision-checked preview. Discard the staging copy on failure. Verify the per-board totals, source links and image hashes. For later site rebuilds, run only the edge command with the packs.

The original studio collection has a separate rights receipt. Add the source links and structured credits to an offline copy before including these publishers in an edition.

```sh
node deploy/atlas-credits.mjs STAGED_DATA Pour-Discover.json NEW_OVERLAY
```

This checks the original receipt digest, matches each save on both studio nodes, and rebuilds their search records. Apply the overlay to the offline copy, retaining the original media. A mismatch stops the import. Keep all private boards, other creators’ records, notices and credentials out of the build.

Follow [Curating Discover](curation.md) for the optional larger edition. `registry/edition.json` lists the additional studio publishers. Set aside one consecutive loopback port per publisher above the first three ports. On startup the gateway checks the list, loads the studio indexes and public boards, and keeps new independent publishers on the live registry. Replace edition data while the service is stopped and restart to load it. Without an edition, startup rebuilds eligible showcase search records from the existing public example nodes. Inspect a public projection with `pour registry index SLUG --json` against its creator library.

Use the gateway for every board manifest. The [edge configuration](../deploy/showcase.caddy) checks each studio media request against the corresponding live publisher before serving a local copy. Check the generated files against the origin and compare hashes before serving them. Set `POUR_ORIGIN` to the gateway upstream and `POUR_PUBLIC_FILES` to the read-only release directory, or point `/srv/pour-public/current` at it. Validate the configuration before reload. Keep the prior release, proxy configuration and studio data for rollback. Preserve the live reports and decisions through a rollback. Never restore a proxy that bypasses active withdrawals. Downloaded copies can remain on visitors’ devices.
