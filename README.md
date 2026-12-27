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
pour flow create studio signup --title "First visit" --app "Studio"
pour flow add-step studio signup "$ID" --screen-name Welcome --caption "Opening screen" --interaction "Tap Start"
pour flow show studio signup
pour styleguide tokens.json --board studio
pour search --kind flow
pour search poster --tag print
pour board list
pour board show studio
```

A style guide is a JSON object with string arrays. Colors use six-digit hex.

```json
{"colors":["#dc1f3a"],"fonts":["Inter"],"type_scale":["16px"],"radii":["8px"],"spacing":["12px"]}
```

PNG, JPEG, GIF, WebP and SVG use Blood decoders. SVG support is limited to the shapes and styles understood by Blood. Animated files use the first frame. HTTP and HTTPS saves require curl. HTML saves keep the original page and use a generic card for the preview. MP4 and WebM previews require FFmpeg. TTF and OTF specimens require ImageMagick. Use trusted files and URLs.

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

Add `--dry-run` to preview a mutation. Use `--json` for compact output. Exit codes are 0 for success, 1 for failure, 2 for usage, 3 for missing resources, 4 for refusal or contention and 5 for a stopped service.

[Contributor guide](AGENTS.md) · [Issues](https://github.com/wlkr-si/pour/issues) · [MIT license](LICENSE)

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

Follow keeps board manifests and thumbnails offline. Repour downloads the original, checks SHA-256 and saves attribution. Append an item ID to `@gallery/studio` to copy one save. A direct board URL also works. Set `POUR_REGISTRY` to resolve handles outside the local cache. Claiming a handle and setting a local display name are separate actions.
