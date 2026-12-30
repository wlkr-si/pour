# Pour CLI and agent reference

Set `POUR_HOME` to select a library. Check `pour status --json` before changing one. `pour describe --json` describes the installed binary's commands, flags, desktop pages, socket aliases, error codes and MCP schemas. `pour skill` prints the bundled agent guide.

```text
pour help [--help] [-h]
pour version [--version] [-V]
pour describe
pour skill
```

Each entry in `describe.commands` contains `name`, `request`, `flags` and `mutates`. The rest of the response contains `name`, `version`, `pages`, `socket_aliases`, `request`, `error`, `error_codes`, `exit_codes` and `mcp`. The seven `export` forms, two `save` forms and two `search` forms have separate entries.

- `--json` requests compact JSON. Errors also go to stdout as `{"code":"usage","message":"…","changed":false}`. `watch` emits multiple JSON lines, servers emit a startup receipt and `mcp` uses its own stdio protocol. `skill` without `--json` prints Markdown. A token export without `--out`, `--json` or `--dry-run` prints the token text directly.
- `--dry-run` previews the supported mutating commands. A response with `dry_run: true` can report `changed: true` when the operation would make a change. Network-backed previews can still fetch input.
- `--yes` confirms permanent purge or authorizes garbage collection. `--replace` authorizes replacement where listed in the syntax.

| Exit | JSON `code` or result |
| --- | --- |
| `0` | Success |
| `1` | `failed`, `timeout`, `unreachable` or an otherwise unmapped error code |
| `2` | `usage` |
| `3` | `not-found` |
| `4` | `refused`, `busy` or `rate-limited` |
| `5` | `not-running` |

## Library and boards

```text
pour init [--handle NAME] [--display-name TEXT] [--bio TEXT] [--node-url URL] [--claim-token VALUE]
pour status
pour history [--board SLUG] [--action KIND] [--limit N]
pour profile [--display-name TEXT] [--bio TEXT] [--website URL] [--pin-boards SLUG,...]
pour board list
pour board create SLUG [--smart] [--query TEXT] [--orientation portrait|landscape|square] [--camera TEXT] [--min-width N] [--section NAME] [--color HEX] [--mood warm|cool|dark|light|vivid|muted] [--tag TAG] [--kind save|note|flow|styleguide] [--title TEXT] [--description TEXT] [--visibility private|unlisted|public] [--tags CSV]
pour board edit SLUG [--title TEXT] [--description TEXT] [--tags CSV] [--rename NEW-SLUG] [--dry-run]
pour board show SLUG
pour board cover SLUG ITEM_ID
pour board publish SLUG [--visibility private|unlisted|public] [--dry-run] [--if-revision REVISION]
pour pin BOARD ITEM_ID --x NUMBER --y NUMBER
```

`init` returns `node`. `status` works before initialization and returns `version`, `library`, `initialized`, `running`, `window_open`, `page`, `boards`, `items`, `flows` and `changed`. `profile` returns `profile`. Call it without flags to read it, or pass an empty value to clear a field. Public profile views include only public pins.

`history` returns `events` newest first. Each event has `ts` in Unix milliseconds, `action`, `board`, `target` and `detail`. Moves between boards may include an opaque `move_revision`. It lets an immediate retry confirm the exact destination when a credit required a new ID. If those boards have changed and the credit is ambiguous, inspect the destination before retrying. The default limit is 50 and the allowed range is 1–500. A board filter includes moves into that board. Dry runs do not add events.

`board list` returns `boards`. Create, edit, show, cover, publish and pin return `board`. `board publish` defaults to `public`. Smart boards are private, read-only searches across regular boards. For example, `pour board create leica --smart --orientation landscape --camera leica --min-width 100` combines all three filters. Minimum width is in pixels.

Use `board publish SLUG --visibility public --dry-run --json` for a review. Check `current_visibility`, the proposed `board`, its original files and any `design_md`. Confirm the same command with `--if-revision REVISION` in place of `--dry-run`. To withdraw a board, use `private` for both steps. Each revision covers the library, board content, current visibility, requested visibility and brief. Restoring identical content can restore the same revision. If confirmation returns `refused`, check a fresh preview. If a write returns a `warning`, inspect the saved `board.visibility` before running `pour reindex` to refresh the search index. Without a revision, a valid command applies immediately.

`board edit` requires at least one edit flag and works on regular and smart boards. Omit fields to keep their current values. Pass an empty description or tag list to clear that field. Use `--rename` to change the slug. The destination slug must be free in both the live library and board trash. The rename moves snapshots and item trash, updates profile pins and the search index, and changes the board's public URL. The response includes `changed`, `dry_run` and `board` with the resulting fields.

## Saving and ingesting

```text
pour save FILE_OR_URL [--board SLUG] [--require-private] [--title TEXT] [--tags CSV] [--source-url URL] [--author NAME] [--license NAME --license-url URL [--credit TEXT] [--provider NAME] [--changes TEXT]] [--kind styleguide] [--section NAME] [--caption TEXT]
pour save --from-list FILE [--board SLUG] [--require-private] [--tags CSV] [--section NAME] [--dry-run]
pour link URL [--board SLUG] [--title TEXT] [--caption TEXT] [--dry-run] --json
pour note TEXT --board SLUG [--require-private] [--author TEXT] [--tags CSV] [--source-url URL] [--section NAME] [--caption TEXT]
pour styleguide FILE_OR_URL --board SLUG [--require-private] [--title TEXT] [--tags CSV] [--source-url URL] [--caption TEXT]
pour annotate BOARD ITEM_ID (TEXT | --clear) [--dry-run]
pour watch DIR --board SLUG [--tags CSV] [--section NAME] [--once] [--timeout SEC]
pour clip-url URL --board SLUG [--require-private] [--flow SLUG] [--styleguide] [--title TEXT] [--tags CSV] [--section NAME] [--headless]
pour crawl URL --board SLUG --flow SLUG [--routes PATH_CSV] [--pages NUMBER] [--mobile]
pour import PATH --from pour [--registry URL] [--dry-run]
pour import PATH --from folder|eagle|bookmarks|arena|markdown|feed --board SLUG [--dry-run]
pour import --css FILE.css --board SLUG [--require-private] [--title TEXT] [--tags CSV] [--section NAME] [--dry-run]
pour import --tokens FILE.json --board SLUG [--require-private] [--title TEXT] [--tags CSV] [--section NAME] [--dry-run]
pour flow create BOARD SLUG [--screens ID,ID] [--app NAME] [--app-name NAME] [--title TEXT] [--tags CSV] [--require-private]
pour flow add-step BOARD SLUG [ITEM_ID] [--item ID] [--screen-name TEXT] [--name TEXT] [--caption TEXT] [--interaction TEXT] [--require-private]
pour flow edit-step BOARD SLUG --index N [--item ID] [--screen-name NAME] [--caption TEXT]
pour flow move-step BOARD SLUG --index N --to M [--item ID]
pour flow show BOARD SLUG
```

Omit `--board` on `save` or `--into` on `repour` to use Inbox. The first successful write creates a private `inbox` board. A dry run leaves it uncreated. If Inbox is public, unlisted, smart or in the trash, the implicit save is refused. Other destinations must already exist. An explicit public destination can make additions visible immediately.

`link` saves an HTTP or HTTPS URL as a private bookmark without contacting the site. Omit `--board` for private Inbox or choose an existing private regular board. The first successful write creates Inbox if needed. Use `--dry-run` to preview without creating the board or item.

The JSON response contains `changed`, `dry_run` and `item`. The item has `kind: "note"`, the normal `id`, `hash` and `mime`, and the original URL in `source_url`. Use `--title` to label the bookmark and `--caption` to add context. A blank or omitted title uses the full address.

Saving the exact address on the same board again returns the original bookmark with `changed: false`, even if you supply a new title or caption. Use `annotate` to change the caption. Two different addresses can have the same title.

To make a flow from existing pictures in one write, pass `--screens` with their comma-separated IDs in display order. Each step starts with the save’s title. A missing picture leaves the board unchanged. Retry the same slug and ordered IDs to get the existing flow with `changed: false`, including any edits to the labels. A different sequence needs a new slug. Use `--dry-run --json` to inspect the proposed `flow.steps` before writing.

Use `--require-private` on `save`, `save --from-list`, `note`, `styleguide`, `import --css`, `import --tokens`, `clip-url`, `flow create`, `flow add-step`, `repour`, `copy` or `move` for an action presented as private. Pour checks the destination under the write lock and requires a private or local regular board. For `copy` and `move`, the check applies to `--to`. A board that has become public or unlisted is refused. With this flag, `clip-url` can omit `--board` to use Inbox.

`save`, `note` and `styleguide` return `item`. `watch` emits a `ready` event with `directory` and `board`, then per-file events with `file` and either `result` or `problem`. The `done` event includes `changed`, `dry_run`, `saved`, `duplicates` and `errors`.

`save --from-list` reads up to 500 local paths from a UTF-8 file, one per line. Blank lines are skipped. Use absolute paths or paths relative to the working directory. Use Inbox or an existing regular board. `--tags` and `--section` apply to new saves in the batch. The response includes `changed`, `dry_run`, the counts `saved`, `unchanged` and `failed`, plus `items` (`path`, `id`, `changed`) and `errors` (`path`, `code`, `message`). Check `failed` and `errors` even on exit 0, since the command continues after individual file failures. Duplicate saves on the destination board count as `unchanged`.

`annotate` records why a reference is on a regular board. Pass one quoted caption of 1–2048 bytes with some non-whitespace text and no leading `--`, or pass `--clear` to remove it. The response includes `changed`, `dry_run` and `item`. Repeating the same caption or clearing an empty caption gives `changed: false`. Captions are searchable, appear in compiled `DESIGN.md` files and are public in published board manifests. For an item shown on a smart board, annotate it on its original board.

`clip-url` uses headless Chromium and returns `item`, `styleguide` and `flow`. `crawl` captures up to 12 same-origin screens and returns the ordered `flow` and merged `styleguide`. Folder and migration imports return `board`, `imported` and `duplicates`. `arena`, `markdown` and `feed` consume local exports and any bundled images offline. `feed` accepts Atom or RSS.

Preview a browser Saved export with `pour import pour-references.json --from pour --dry-run --json`. This reads only the selected file, even without an initialized library. It checks the version 1 format and lists board names, destination slugs and link counts. Preview never contacts a registry or creator. Empty collections create no boards. If a registry hosts creators under `/nodes/<handle>`, use that registry's origin for both preview and import.

After confirmation, omit `--dry-run`. Pour resolves each creator through the configured registry and requires the same verified origin. An item link must match its original ID, hash and declared kind. A flow link selects one sequence and its screens in order, with a revision that must still match. A board link copies its current public saves and flows. Each new private board gets its Saved title and a dedicated slug. A private marker travels with the board through renames, trash, restore and library backups. Preview shows the proposed slug. Apply returns the current local slug. Pour refuses unrelated, trashed, smart or nonprivate destinations. It preserves source attribution, skips exact duplicates and leaves Following and publishing unchanged. If two different sources use the same flow slug, both flows are kept with distinct local names. Reimporting the same source flow keeps your local captions and other edits when the saved sequence still matches.

Inspect `references`, `saved` and `failed` in the result and on each entry in `boards`. These count requested links, newly saved items and unsuccessful links, respectively. One board link can add several saves. Preview reports zero saved and failed. Check `errors` even on exit 0 for the destination `board`, zero-based link `index`, `code` and `message`. Completed links remain saved if another fails. Retry the export after correcting a failed link. If `reindex` is true, the saves are on disk and `pour reindex` will refresh search.

The export limit is 4 MB, 128 boards and 512 links. A run allows 512 original downloads and 256 MB of originals, up to 128 MB per file. Pour stops starting requests after three minutes. Each whole-board link must fit in one run. Save individual links from larger boards.

`import --css` reads CSS declarations, including `:root` variables and Tailwind v4 `@theme` blocks. `import --tokens` reads a W3C Design Tokens Community Group (DTCG) JSON object up to 16 levels deep. Each takes a regular local UTF-8 file up to 4 MB and saves the supported token values as one style guide. The file must contain a supported color or font family. Pour refuses malformed input with `code: "refused"` and exit 4.

The token importers create a local board if the slug is unused. Use `--title`, `--tags` and `--section` to label the style guide. The response includes `changed`, `dry_run`, `board` (the slug), `imported`, `duplicates` and the style guide `item`. A repeat import of the same style guide on the same board reports one duplicate. With `--dry-run`, the receipt describes the planned import without creating the board or writing to the library. See the [token round trip workflow](workflows.md#13-design-system-token-round-trip) for re-export examples.

Flow commands return `flow` with ordered `steps`. Use `--item` to select an item explicitly and `--index` to select a step for editing or moving. For a PNG of the steps, see [Posters and packs](#posters-and-packs).

## Searching and visual intelligence

```text
pour search [QUERY] [--board SLUG] [--color HEX_CSV] [--tag TAG] [--kind save|note|flow|styleguide] [--section NAME] [--mood warm|cool|dark|light|vivid|muted] [--orientation portrait|landscape|square] [--camera TEXT] [--min-width N] [--limit N] [--sort recent|lightness|hue]
pour search [QUERY] --save-smart SLUG [--title TEXT] [--color HEX_CSV] [--tag TAG] [--kind save|note|flow|styleguide] [--section NAME] [--mood warm|cool|dark|light|vivid|muted] [--orientation portrait|landscape|square] [--camera TEXT] [--min-width N] [--dry-run]
pour similar ITEM_ID [--board SLUG] [--tag TAG]
pour color COLOR
pour sample FILE [--count 1..8]
pour facets [BOARD] [--dry-run]
pour harmony HEX_OR_BOARD [--scheme complementary|analogous|triadic|split|ramp] [--board SLUG]
pour palette (BOARD [--cvd] | IMAGE) [--count 5..8] [--out FILE.png] [--theme light|dark] [--replace]
pour palette --all [--count 1..8] [--cvd] [--out FILE.png] [--theme light|dark] [--replace] [--dry-run]
pour palette-diff BOARD_A BOARD_B [--out FILE.png [--theme dark|light] [--replace]] [--dry-run]
pour theme BOARD [--out FILE.png] [--theme dark|light] [--replace]
pour contrast BOARD [--out FILE.png] [--theme dark|light] [--replace] [--dry-run]
pour cluster BOARD [--groups 3..6] [--by color|visual] [--apply-sections] [--replace] [--dry-run]
pour related BOARD [--include-following] [--limit N]
```

`search` and `similar` return `results` with `board`, `item`, `distance` and `hamming` per hit. Search ranks all query terms, including matches in captions, tolerates typos and compares requested `#rrggbb` colors in OkLab. `similar` uses visual hashes with palette distance and excludes the source ID. Quote color arguments in a shell.

`search --save-smart` creates a private smart board that reruns the ranked search across regular boards. Supply a query or at least one filter and omit `--board`, `--sort` and `--limit`. The title defaults to the destination slug. The response contains `changed`, `dry_run`, the resolved `board` and `matches` counting items and flows. Use `--dry-run` to preview the result before creating the board. A missing query and filters returns `usage` with exit code 2. A slug already in use or held in trash returns `refused` with exit code 4.

`color` inspects a quoted `#rgb`, `#rrggbb`, `rgb(...)` or `hsl(...)` value without an initialized library. It returns `changed: false`, normalized `hex`, `rgb` channels (0–255), `hsl` (degrees and percentages), `oklab` (`l`, `a`, `b`), `oklch` (`l`, `c`, `h`) and `mood`. It reports WCAG ratios and grades against Paper and Obsidian in `contrast_paper`, `contrast_obsidian`, `grade_paper` and `grade_obsidian`, plus a suggested `ink` and its `contrast_ink`.

The `cvd` object gives simulated hex values for `protanopia`, `deuteranopia` and `tritanopia`. The `harmonies` object gives arrays of hex values for `complementary`, `analogous`, `triadic`, `split_complementary` and `ramp`. Malformed values and alpha channels return `code: "refused"` and exit 4.

`sample` reads a local PNG, JPEG, WebP or GIF without an initialized library. The file must have a matching extension, fit within 32,000,000 bytes and contain at most 40 million pixels. The result includes `changed: false`, `file`, `format`, `bytes`, `width`, `height`, `aspect_ratio`, `orientation` and a 64-bit integer `dhash`. Orientation is `portrait`, `landscape` or `square` based on the image dimensions. Malformed images are refused.

`--count` requests 1–8 swatches and defaults to 5. Each entry in `swatches` has `hex`, `weight`, OkLCh values `l`, `c`, `h`, `mood`, `contrast_paper`, `contrast_obsidian`, `ink` and `contrast_ink`. JPEG `exif` contains available camera fields from `make`, `model`, `lens`, `focal_mm`, `aperture`, `iso` and `taken_at`. GPS is excluded. `exif` is null when no camera metadata is available.

`facets` counts available filters across regular boards in the local library. Supply a regular board slug to count its contents or a smart board slug to count its current matches. The response includes `changed: false`, `dry_run`, `boards`, `items` and `flows`. `boards` counts all local boards when unscoped and is 1 for a board request. `items` excludes flows, which have their own total and appear under `kinds`.

The `kinds`, `sections`, `tags`, `domains`, `cameras`, `orientations`, `moods` and `visibility` arrays contain `{value, count}` objects sorted by descending count and then ascending value. Mood counts can overlap. `visibility` always counts all local boards, even for a scoped request. `--dry-run` sets `dry_run: true` on the same read-only report.

`harmony` uses a `#rrggbb` color or the leading swatch of a board. The default `complementary` scheme returns two swatches. `analogous`, `triadic` and `split` return three, and `ramp` returns nine. The response contains `changed: false`, `base` (hex), `scheme` and `swatches`. Each swatch has `hex`, OkLCh values `l`, `c`, `h`, contrast ratios `contrast_paper` and `contrast_obsidian`, and up to three `matches` ranked by increasing distance. Each match has `board`, `id`, `title`, the closest saved `hex` and its OkLab `distance`. Use `--board` to scope the matches to a local board.

`palette` extracts 5–8 swatches from a board or image and can render a 1600 × 900 PNG.

`palette BOARD --cvd` accepts a local or smart board. It returns four aligned arrays, `normal`, `protanopia`, `deuteranopia` and `tritanopia`, with `hex`, `ink` and `contrast_ink` for each swatch. The three simulated rows use full-severity Machado transforms. `collisions` lists pairs whose OkLab distance drops from at least 0.08 to below 0.05, and `collision_count` counts those entries. Each entry gives the `mode`, original hex values (`a_hex` and `b_hex`), simulated hex values (`sim_a` and `sim_b`) and the two distances (`normal_delta` and `sim_delta`). Add `--out FILE.png` to write the four-row 1600 × 900 specimen in either theme. The export response includes `file`, `width` and `height`. Use `--dry-run` to preview the export and `--replace` to overwrite an existing file.

`palette --all` combines colors across regular local boards, including private boards. It excludes smart boards and followed caches. Each item counts once per board. The JSON includes `board: "all"`, the `boards` and `items` totals, `changed` and `dry_run`. Use `--count` to request 1–8 OkLab swatches. The default is six in `swatches`, or five per row with `--cvd`, which returns the simulation rows and collision report above. A library without visible colors returns `refused` with exit code 4.

Add `--out FILE.png` to export either library palette as a 1600 × 900 card. The default theme is light. The receipt keeps the palette and adds `file`, `width` and `height`. Use `--dry-run` to preview the receipt before writing. An existing PNG returns `refused` with exit code 4 unless you supply `--replace`. Review the library palette before sharing because it includes colors from private boards.

`palette-diff` compares the visible swatches in two local, smart or cached followed boards. Use `@handle/slug` for a board in the follow cache. The comparison works offline and returns `board_a`, `board_b`, `changed: false` and `dry_run`. `distance` averages the nearest-swatch OkLab distances in both directions. `similarity` is 1 at distance 0 and falls to 0 at distance 0.5. `delta_l`, `delta_c` and `delta_warm_share` report board B minus board A with each visible swatch weighted equally. `shared_moods` lists the moods in both palettes. `pairs` and `reverse_pairs` give each direction's nearest matches as `from_hex`, `to_hex` and `delta_oklab`.

Add `--out FILE.png` to render a 1600 × 900 palette comparison. The response retains the comparison and adds `file`, `width`, `height` and `changed: true`. The default theme is light. Use `--dry-run` to preview the same report with `dry_run: true` before writing, and `--replace` to overwrite an existing PNG. An existing destination without `--replace` returns `code: "refused"` and exit 4.

`theme` derives both `light` and `dark` from a local or smart board. Empty boards use fallback colors. Each mode has 11 hex colors called `background`, `surface`, `foreground`, `muted`, `muted_foreground`, `primary`, `primary_foreground`, `accent`, `accent_foreground`, `border` and `ring`. The report includes the board slug and save count. Each of `checks.light` and `checks.dark` lists six text pairs with role names, hex values, WCAG ratio and grade. All six meet at least 4.5:1.

Use `--out FILE.png` for a 1600 × 900 specimen showing both modes. `--theme` selects the card background and defaults to light. Preview the receipt with `--dry-run`. Existing files require `--replace`.

`contrast` uses up to six swatches from a local or smart board and adds Paper (`#F5F4F1`) and Obsidian (`#181817`). Its WCAG 2.1 report returns `board`, `changed`, `dry_run`, `swatches`, `pairs`, `aa_count`, `aaa_count` and `best_pair`. Each ordered pair contains `bg`, `fg`, `ratio` and `grade`. A ratio of 7 or higher earns `AAA`, 4.5 or higher earns `AA`, and 3 or higher earns `AA Large`. Lower ratios earn `Fail`. Both directions count separately, and `aa_count` includes AAA. `best_pair` gives a highest-ratio pair.

Add `--out FILE.png` to render the 1600 × 900 matrix. The response adds `file`. The default theme is light. The poster labels large-text-only pairs `AA+` and failing pairs with a dash. Use `--dry-run` to return the report without writing the PNG and `--replace` to overwrite an existing file.

`cluster` groups saves deterministically by OkLab color or visual dHash. It defaults to four groups by color and caps the number of groups at the number of saves. The response contains `changed`, `dry_run`, `assigned` (the number of section assignments) and `clusters`. Each cluster has `label`, `mood`, a lead swatch `hex`, up to three top `tags`, `count` and `items` (save IDs). Use `--apply-sections --dry-run` to preview section names and counts. Applying requires a regular board and fills empty sections. Add `--replace` with `--apply-sections` to include saves that already have sections.

`related` returns `changed: false`, `dry_run` and `related`, an array with `board` (slug), `owner` (handle, or an empty string for a local board), `title`, `score` (0–1), `palette_distance`, `shared_tags` and `items` (item count). It ranks other regular local boards by decreasing score, breaking ties by owner and slug. The score uses OkLab palette similarity, tag overlap and visual dHash similarity, with twice the weight on palette similarity. `--include-following` adds cached boards and works offline. `--limit` takes a positive integer. Without it, the command returns every ranked board.

## Taste analytics

```text
pour stats [--public] [--board SLUG] [--out FILE.png] [--theme dark|light] [--replace] [--dry-run]
pour digest [--days 1..365] [--out FILE.png] [--theme dark|light] [--replace] [--dry-run]
```

`stats` summarizes all regular boards or one regular board with `--board`. `--public` limits the analytics to public boards and reports zero for storage bytes and snapshots. With `--public --board SLUG`, the slug must identify a public board. A public scope with no matching board returns `not-found`.

| Field | Value |
| --- | --- |
| `counts` | Integer counts for `boards`, `saves`, `notes`, `styleguides`, `flows` and `snapshots`. |
| `bytes` | Integer byte counts for `blobs`, `thumbs` and `mirrored`. Local media are counted once per hash. With `--board`, mirrored bytes count only originals whose hashes appear on that board. |
| `palette` | Up to six swatches with `hex`, OkLCh values `l`, `c`, `h`, `mood` and `weight`. |
| `moods` | Six entries for `warm`, `cool`, `dark`, `light`, `vivid` and `muted`. Each has `mood`, `count` and `share` (0–1). Shares use the dominant color of each classified save. |
| `orientations` | Integer save counts for `portrait`, `landscape` and `square`. |
| `top_tags`, `top_cameras`, `top_domains` | Arrays of `{tag, count}`, `{camera, count}` and `{domain, count}` respectively. The response includes up to eight tags, five EXIF camera names and five source domains. |
| `changed`, `dry_run` | Booleans. `changed` is true when a Taste Card write is requested. |
| `file`, `width`, `height` | Present with `--out`, including in a dry run. The dimensions are 1600 × 900. |

`--out` renders a Pour Taste Card PNG. The default theme is `light`. Use `--replace` with `--out` to overwrite an existing PNG. Use `--dry-run` to return the analytics and output metadata without writing the file.

`digest` summarizes a rolling period of 1–365 days, defaulting to 7. It uses creation times for items on local regular boards, including private boards. The `saves` total counts every recent board item, including notes and style guides. `boards_touched` counts boards containing recent items. `flows` counts flows with at least one step referencing a recent item.

The report includes `days`, `changed`, `dry_run`, up to eight `top_tags` and five `top_domains` as `{value, count}` rows, up to six palette `swatches` and six recent `highlights`. Each highlight contains `board`, `id`, `title`, `kind` and `created_at` in Unix milliseconds.

Add `--out` to write a 1600 × 900 PNG card. The default theme is `light`. The receipt adds `file` and reports `changed: true` when a write is requested. Use `--dry-run` to preview the receipt without writing and `--replace` to overwrite an existing PNG. Review the card before sharing because it can include private previews, titles, tags and source domains.

## Curation and maintenance

```text
pour tag list [--board SLUG]
pour tag rename OLD NEW [--board SLUG]
pour tag add BOARD ID,... --tags CSV
pour tag remove BOARD ID,... --tags CSV
pour section list [--board SLUG]
pour section rename OLD NEW [--board SLUG]
pour move ID --from BOARD --to BOARD [--require-private] [--section NAME]
pour copy ID --from BOARD --to BOARD [--require-private] [--section NAME] [--dry-run]
pour trash list [--board SLUG]
pour board delete SLUG
pour board restore SLUG
pour board purge SLUG --yes
pour item delete ITEM_ID --board SLUG
pour item restore ITEM_ID --board SLUG
pour item purge ITEM_ID --board SLUG --yes
pour delete ITEM_ID --board SLUG
pour restore ITEM_ID --board SLUG
pour purge ITEM_ID --board SLUG --yes
pour dedupe [--board SLUG] [--threshold 0-64]
pour doctor [--fix]
pour gc [--yes]
pour reindex
```

Taxonomy lists return `tags` or `sections`. Renames report `boards_updated` and `items_updated`. Tag edits return changed `ids`. `move` returns `id` and can report `cleared_cover` and `removed_steps` from the source board.

`copy` adds a save, note or style guide to another regular board using the same original file. It preserves the source item, cover and flow steps. Use `--section` to set the destination section. The response includes `id`, `changed` and `dry_run`. A repeat reports `changed: false` and leaves the destination item's metadata intact.

When two creators publish the same file, Pour stores one original and preserves both credits. If the destination needs a different item ID, `copy` and `move` return the requested `id` plus the new `destination_id`. Use the destination ID for subsequent edits there. If an uncredited file conflicts with an existing credit, the command refuses the transfer and keeps both boards intact. Use Pour 0.3.0 or later to open boards and archives with these [distinct item IDs](protocol.md#item).

Delete moves a board or item to trash. Restore brings it back. Purge permanently removes its trash record. `dedupe` returns visual `clusters` for review. `doctor` checks the library and can repair previews and the index with `--fix`. `gc` previews by default and reports `orphan_blobs`, `orphan_thumbs`, `reclaimable_bytes` and `deleted`. `reindex` rebuilds `index.sqlite`.

`trash list` is read-only and returns `changed: false` and two arrays, `boards` and `items`, newest first within each array. Board entries contain `slug`, `title`, `items` and `flows` (counts). Item entries contain `board`, `id`, `kind` and `title`. Each entry has `deleted_at` in Unix milliseconds, `restorable` and `conflict`. `--board SLUG` filters both arrays. A live board at the deleted board's slug is a board conflict. A missing or non-editable destination board, or a live item with the same ID, is an item conflict. Check `restorable` before running a restore.

## Snapshots and diff

```text
pour snapshot create BOARD NAME [--note TEXT] [--replace]
pour snapshot list BOARD
pour snapshot diff BOARD NAME
pour snapshot restore BOARD NAME [--dry-run]
pour diff BOARD_A BOARD_B [--out FILE.png] [--theme dark|light] [--replace]
pour backup create --out FILE.pourbackup [--replace] [--dry-run]
pour backup verify FILE.pourbackup
pour backup restore FILE.pourbackup --into DIRECTORY [--dry-run]
pour bundle create BOARD --out FILE.pourpack [-o FILE.pourpack] [--replace]
pour bundle import FILE.pourpack [--into SLUG]
pour merge DIRECTORY [--board SLUG]
```

Snapshots save a board's manifest, including flows and visibility. Create returns `snapshot`, list returns `snapshots`, and diff returns `diff`. Restore verifies originals and can create a backup snapshot before applying the saved state. `--dry-run` verifies originals and previews the restore without writing a backup or changing the board. Board diff compares local slugs or cached `@handle/board` references. `--out` adds `file`, `width` and `height` for the 2400px-wide comparison poster.

A `.pourbackup` archive contains private library data including boards, referenced originals, history and snapshots. Creation strips the claim token and excludes the clipper token. Restore requires a new or empty directory and rebuilds the thumbnails and index.

| Command | Success response |
| --- | --- |
| `backup create` | `changed: true`, `dry_run`, `file` (archive path), `bytes` (archive size) and integer counts for `boards`, `snapshots` and `blobs`. Use `--replace` to overwrite an archive. |
| `backup verify` | `ok: true`, `changed: false`, `dry_run: false`, integer counts for `boards`, `snapshots`, `blobs` and `files`, and `restored_to: ""`. Verification checks the archive and referenced originals. |
| `backup restore` | `ok: true`, `changed: true`, `dry_run`, the same counts as verify, and `restored_to` (destination path). A dry run verifies the archive and destination without writing files. |

A `.pourpack` bundle transfers one board. Import uses a private destination board and accepts `--into` to choose its slug. In `bundle create`, `-o` is an alias for `--out`. `merge` reads another initialized library and can select one board or all regular boards. It keeps local edits, matches each credited save by source and file, and updates imported covers and flow steps to use the destination IDs.

## Board audits and offline handoff

```text
pour audit BOARD [--dry-run]
pour deck BOARD --out DIRECTORY [--format portrait|square|landscape] [--theme dark|light] [--replace] [--dry-run]
pour export BOARD --slideshow FILE.html [--theme dark|light] [--force] [--dry-run]
pour export --single-file BOARD --out FILE.html [--theme light|dark] [--replace] [--dry-run]
pour export --pdf BOARD --out FILE.pdf [--theme light|dark] [--replace] [--dry-run]
pour export --svg BOARD --out FILE.svg [--theme light|dark] [--replace] [--dry-run]
pour font FILE.ttf|FILE.otf [--out FILE.png] [--theme dark|light] [--replace] [--dry-run]
```

`audit` checks a regular board or the results of a smart board. It reports `board`, `changed: false`, a `score` from 0 to 100 and `counts` for `error`, `warn` and `info`. The score starts at 100 and deducts 15 per error, 5 per warning and 1 per info finding, with a floor of zero. `--dry-run` returns the same read-only report.

`palette_checks` lists each distinct swatch with its contrast against Paper and Obsidian, AA and AAA flags for both, and the best `ink` and its contrast ratio. `findings` entries contain `code`, `severity`, `target` and `message`. Findings cover contrast, similar swatches, missing reference metadata, incomplete style guides and broken or incomplete flow steps.

`deck` exports up to ten numbered PNGs from a regular or smart board. Formats are portrait (1080 × 1350, default), square (1080 × 1080) and landscape (1600 × 900). The default theme is dark. The deck opens with a cover, adds a palette when available, groups saves and notes four per slide, includes up to four steps from the first non-empty flow, and closes with credits.

The response contains `changed`, `dry_run`, `board`, `dir`, `format`, `theme`, `width`, `height` and the ordered `slides` filenames. `--dry-run` reports the plan with `changed: true` without writing files. Use a new or empty directory. A non-empty directory returns `refused` with exit code 4 unless you supply `--replace`. Replacement updates Pour slides, removes stale Pour slides and preserves unrelated files. A filename collision with an unrelated file still returns `refused`.

`export BOARD --slideshow FILE.html` writes an offline presentation from a regular or smart board. It opens in light mode by default. A cover and palette precede up to 24 items and the board’s flows, with up to three steps per flow slide. The 32 MB limit includes embedded previews. The receipt contains `changed`, `dry_run`, `board`, `file`, `theme`, `slides`, `items`, `flows` and `bytes`. Use `--dry-run` to measure a new file without writing it. An existing path returns `refused` (exit 4) unless you supply `--force`. See the [client presentation workflow](workflows.md#17-client-presentation-slideshow).

`export --single-file` writes one self-contained HTML file with inline styles, PNG previews, notes, style-guide cards and flow steps. Open it locally in a browser. The theme defaults to `light`, and the file is limited to 32 MB. The response returns `changed`, `dry_run`, `board`, `file`, `theme`, `items`, `flows` and `bytes`. Use `--dry-run` to check the contents count and size before writing and `--replace` to overwrite an existing file. Review private previews, notes and captions before sharing the HTML.

`export --pdf` writes a PDF 1.4 lookbook on US Letter pages with a board palette, saved previews, quotes and flow storyboards. The theme defaults to `light`. The export is limited to 12 pages and 32 MB and can include private board content. The response returns `changed`, `dry_run`, `board`, `file`, `theme`, `pages` and `bytes`. Use `--dry-run` to render and measure the lookbook without writing it. An existing output is refused with exit code 4 unless you supply `--replace`.

`export --svg` writes a self-contained 1600px-wide vector sheet from a regular or smart board. It includes editable SVG text and palette swatches, plus embedded PNG previews among the first 18 items. It defaults to `light` and is limited to 16 MB. The response contains `changed`, `dry_run`, `board`, `file`, `theme`, `width`, `height`, `items` and `bytes`. Use `--dry-run` to measure the sheet without writing it. An existing output returns `refused` with exit code 4 unless you supply `--replace`. Review the sheet before sharing because it can include private previews and captions.

`font` inspects a local TrueType or OpenType file up to 16 MB and can run without a library. The response includes `format`, family and style names, `version`, license and copyright text when present, `weight_class`, `width_class`, `italic`, `bold`, `regular`, `monospace` (boolean), `glyphs`, `bytes` and `tables` (table tags). Invalid or truncated font data returns `refused` with exit code 4.

Add `--out FILE.png` to write a 1600 × 900 Font Spec Card with the font’s names, weight, style, glyph count, license and table tags. The default theme is light. The receipt retains the metadata and adds `changed: true`, `dry_run`, `file`, `width` and `height`. Use `--dry-run` to preview that receipt without writing. An existing PNG returns `refused` with exit code 4 unless you supply `--replace`.

## Markdown vaults

```text
pour export --markdown DIRECTORY [--board SLUG] [--dry-run]
pour import --from markdown DIRECTORY/boards/SLUG.md --board TARGET [--dry-run]
```

Choose a new or empty destination directory. The export writes `index.md`, `boards/SLUG.md` for each exported board, and one verified copy of each original under `assets/HASH.EXT`. Board files use YAML frontmatter and include sections, notes, design rationale, flow step tables and style-guide summaries. `--board` selects one regular board. By default the export includes every regular board, including private boards and their original media with embedded metadata.

The response includes `changed`, `dry_run`, `directory`, `boards` (an array of slugs) and `assets` (the unique original count). `--dry-run` validates the export and counts the originals without writing the vault.

Check the source links and creator credits before sharing a folder. Keep `index.md` and `assets/` in place when importing a board file so Pour can verify its local media. A Pour vault keeps captions and source URLs on supported images and quoted notes, including saved links. Notes also keep their authors. It treats creator links as text and combines identical files. To move a board between libraries with distinct creator records and ordered flows intact, use a `.pourpack` archive.

## Networking and registry

```text
pour serve [--port NUMBER] [--public]
pour export --static DIRECTORY [--board SLUG] [--strip-exif] [--with-sheets] [--dry-run]
pour follow HANDLE_DOMAIN_OR_URL [--mirror] [--registry URL] [--handle NAME]
pour starter-pack create --out FILE.json --title TEXT [--description TEXT] [--handles CSV] [--replace] [--dry-run]
pour starter-pack follow FILE.json [--mirror] [--dry-run]
pour following [--status | --recent [--limit N]]
pour sync [--mirror]
pour verify-node HANDLE_DOMAIN_OR_URL [--registry URL]
pour public-flows BOARD_REF [--registry URL] [--handle NAME] [--cache --flow SLUG --flow-revision HEX [--dry-run]]
pour repour BOARD_OR_ITEM_REF [--into BOARD] [--require-private] [--hash HASH] [--registry URL] [--handle NAME]
pour repour BOARD_REF --flow SLUG [--flow-revision HEX] --require-private [--into BOARD] [--registry URL] [--handle NAME]
pour registry serve [--port NUMBER] [--public]
pour report @HANDLE/BOARD/ITEM --hash HASH --reason copyright|credit|safety|other [--details TEXT] [--contact ADDRESS] [--registry URL] [--dry-run]
pour registry reports
pour registry decide ID --action hide|dismiss|restore [--dry-run | --yes]
pour registry refresh [--all] [--handle NAME] [--registry URL]
pour claim HANDLE [--node-url URL] [--registry URL]
pour verify HANDLE [--node-url URL] [--registry URL]
pour discover [QUERY] [--registry URL] [--color #rrggbb] [--tag TAG] [--kind save|flow|styleguide] [--sort recent|trending] [--cache]
pour discover --items [QUERY] [--page N [--mood MOOD] [--seed KEY] [--like HASH | --personal]] [--registry URL] [--color #rrggbb] [--tag TAG] [--kind save|flow|styleguide] [--sort recent|trending] [--cache]
pour discover --status [--registry URL]
```

The node and registry listen on loopback by default, on ports 4190 and 4191 respectively. `--public` binds on all interfaces where allowed. The node serves light 1600 × 900 Taste Cards at `/taste.png` for the public library and `/b/SLUG/taste.png` for each public board. Static export writes a public site and supports EXIF stripping. `--with-sheets` includes the same Taste Cards and a contact sheet per public board. See the [HTTP protocol](protocol.md) for published artifacts and registry routes.

To export only one already-public local board, add `--board SLUG`. Check the dry run first. The selected slug must appear as `board` and as the sole entry in `boards`. An older helper may ignore the selection, so stop if either field is missing. Omitting the selector exports every public board. Export keeps the library’s existing visibility settings.

`discover [QUERY]` searches public board listings by creator and board metadata. `pour discover --items "claim a handle" --json` searches public visual saves by indexed text, including titles, captions and tags. Every query term must match the save or its board and creator context. The query goes to the registry. Use `pour search` for your local library, including private saves.

Run `pour discover --items --page 1 --seed blue-paper --json` to mix public images across boards. Try `--tag bauhaus`, `--color '#b23824'` or `--mood warm` with an optional query. Reuse the seed on later pages. Choose a new short lowercase key for a fresh visit. Each page holds up to 100 unique images. Flatten `boards[].items`, sort by ascending `rank` within the page and increment `--page` until `page * page_size >= total`.

Use `--personal` on a paged request to rank each page from this library’s tags, saved work and follows. Omit `--sort` and `--like` for this mode. The registry receives the public filters, query and seed. The local library stays on this device. To explore a particular image, use `pour discover --items --page 1 --like HASH --json` with its full public hash. This sends the selected hash and returns the original separately in `anchor`. MCP `discover_public` accepts `page` and optional `query`, `seed`, `personal`, `like`, `tag`, `color` and `mood`.

Use `pour save FILE --source-url URL --author NAME --license NAME --license-url TERMS --credit TEXT --provider NAME --changes TEXT --json` to record reuse terms on an image. Use a public HTTPS work page and HTTPS terms. Keep the artist distinct from the publisher and describe any adaptations. Review these fields before making the board public.

To flag a specific result, start with `pour report @HANDLE/BOARD/ITEM --hash HASH --reason credit --details 'Original work and requested correction' --dry-run --json`. A preview checks the arguments locally. Sending without `--dry-run` delivers the report, including any optional contact, to the registry operator. Keep the receipt ID. MCP `report_public` supports the same preview through `dry_run`. Only an operator with access to the registry directory can list reports and apply [moderation decisions](curation.md#withdraw-or-restore-a-work).

Item search returns `item_search: true`, matching `boards` and their `items`. Read the containing board’s `handle`, `slug` and `node_url`, and the selected item’s `id` and `hash`. `truncated: true` marks a partial result set. Use the [one-picture workflow](workflows.md#find-and-keep-one-public-picture) to keep just that match.

An unfiltered `discover --cache` saves listings for offline browsing. Run `discover --status` without a query, filters or `--cache` to read that snapshot for the selected registry. Searches need a connection. Adding `--cache` to a search can store previews, while the offline board listing comes from the unfiltered browse.

Discovery and handle lookups use `https://pour.sh` by default. Set `POUR_REGISTRY` for another registry, or pass `--registry URL` to override it for one command. Without either override, `claim`, `verify` and single-handle `registry refresh` use the local development registry at `http://127.0.0.1:4191`. Pour refuses to send `POUR_SESSION` to an implicit destination. Direct node origins and domain aliases skip registry lookup.

For a trusted creator URL, `follow ORIGIN --handle NAME` and `repour BOARD_OR_ITEM_URL --handle NAME` check the handle reported by that node. Direct root origins work without the registry. Use an `@handle` and `--registry URL` to require a fresh registry lookup. For a creator hosted at `REGISTRY/nodes/NAME`, use `@NAME` or pair the URL with `--handle NAME`. Pour checks that the configured registry still lists that exact address as verified.

`follow` caches public boards and previews. `sync` refreshes them, and `--mirror` also keeps verified original media offline. `following` returns `boards`, or `peers` with `--status`. `verify-node` audits a live node.

`pour following --recent --json` reads individual public visual saves from the local follow cache, newest first, without a network request. The default is 24. Use `--limit` for 1–100. The response has `changed: false`, `dry_run: false`, `items` and `truncated`. Each row has `handle`, `node_url`, `board_slug`, `board_title` and the [public `Item`](protocol.md#item) under `item`, including its `id`, `hash` and `created_at`. `truncated: true` means more saves matched than fit in the response. Run `pour sync` when you want to refresh the cache.

`repour @handle/board[/item]` copies a public board or item. Use `@handle/board/ID` with `--hash HASH --require-private` to keep one public picture or style guide without following its creator. The ID is 16 lowercase hexadecimal characters and the hash is 64. The hash pins the selected item's original bytes. An `@handle` repour with `--hash` or `--registry` resolves the current verified site. Other `@handle` repours can use the followed site.

Use `--dry-run --json` to review the destination before saving. With `--hash`, compare the top-level `source` (`handle`, `node_url`, `board_slug` and `item_id`) with your selection. Check it again after applying. The preview can fetch the original, and applying a handle-based save resolves the site again. To use the exact reviewed site, pass its trusted item URL (`https://host/b/board/ID` or `https://host/b/board/?item=ID`) with `--handle NAME`, the same hash and privacy guard.

The top-level `source` is returned even when `changed: false` reports an existing copy. In CLI JSON, saved items carry their own credit in `board.items[].source` and any earlier credit in `original_source`. Duplicate files keep their local metadata. Use `board show` or `search --board SLUG` offline to find saved copies.

`starter-pack create` writes a [Starter Pack](protocol.md#starter-pack) using 1–50 cached followed peers. Supply `--handles @atelier,@mono` to select peers, or omit it to include all followed peers. The response includes `changed`, `dry_run`, `file`, `nodes` and `bytes`. Overwriting an existing pack requires `--replace`.

`starter-pack follow` attempts each peer and returns `followed`, `already_following`, `failed` and per-peer `errors` with `handle`, `code` and `message`, alongside `changed` and `dry_run`. Inspect `failed` even when the command exits successfully. Reachable peers can be cached when others fail. Use `--mirror` to include original media. Dry runs still contact the nodes.

`claim` obtains a `claim_token`. Publish the challenge with `init --claim-token` before calling `verify`. Keep the registry session credentials private. `registry refresh` updates a verified listing. `--all` refreshes verified accounts from the registry's own state directory and returns `refreshed` and `skipped`. `discover` returns `boards`. Add `--cache` to fetch up to three previews per board, prioritizing covers. Each pass attempts up to 24 missing previews within a time budget. Unavailable previews do not hide listings. See [Self-hosting](self-hosting.md) for production setup.

### Keep an exact public flow

List the sequences from [@mono’s Mobile onboarding board](https://mono.pour.sh/b/mobile-onboarding-flow/?flow=onboarding). Use a direct board URL and `--handle` to pin the creator’s site. The metadata-only response includes `handle`, `node_url`, `board_slug` and `flows`. Each flow includes its ordered steps, media hashes and `revision`. The example uses `jq` to select the flow and read the receipt.

```sh
ref=https://mono.pour.sh/b/mobile-onboarding-flow/
listed=$(pour public-flows "$ref" --handle mono --json)
printf '%s\n' "$listed" | jq '.flows[] | select(.slug == "onboarding")'
revision=$(printf '%s\n' "$listed" | jq -er '.flows[] | select(.slug == "onboarding") | .revision')
pour repour "$ref" --handle mono --flow onboarding \
  --flow-revision "${revision:?Review the flow first}" --require-private --dry-run --json
```

For a visual review, run `pour public-flows "$ref" --handle mono --cache --flow onboarding --flow-revision "$revision" --json`. This fetches just the selected flow’s previews, even on a large board. Check `failed` and `failed_hashes` for previews still missing and repeat the command to retry. It leaves your boards and Following alone. Omit the cache options for a metadata-only listing.

Check the creator, step count, revision and private destination in the preview. Repour’s dry run can fetch originals to validate them and writes no saves. Once reviewed, apply with the same revision and read the saved flow from the receipt.

```sh
saved=$(pour repour "$ref" --handle mono --flow onboarding \
  --flow-revision "${revision:?Review the flow first}" --require-private --json) &&
pour flow show "$(printf '%s\n' "$saved" | jq -er '.board.slug')" \
  "$(printf '%s\n' "$saved" | jq -er '.flow.local_slug')" --json
```

The revision covers each step’s screen ID, original hash, screen name, caption and interaction in order. A change to those steps is refused and needs a fresh review. The default destination is private Inbox. Use `--into SLUG` in both commands for an existing private board. A handle reference such as `@mono/mobile-onboarding-flow` resolves through the current registry listing. Once saved, the flow and its credited screens work offline.

## Posters and packs

```text
pour portfolio --out FILE.png [--boards SLUG,...] [--theme dark|light] [--replace]
pour sheet BOARD --out FILE.png [--theme dark|light] [--cols 3|4|5] [--palette] [--replace]
pour flow sheet BOARD SLUG --out FILE.png [--theme dark|light] [--cols 3|4|5] [--replace]
pour styleguide sheet BOARD --out FILE.png [--theme dark|light] [--replace] [--dry-run]
pour export --tokens css|tailwind|dtcg|swiftui|rune BOARD [--out FILE] [--replace]
pour pack [BOARD_OR_CSV] [--all] [--out DIRECTORY] [--publish] [--replace]
pour pack BOARD --selection JSON [--if-revision REVISION] [--require-private] [--out DIRECTORY] [--replace] [--dry-run]
pour recipe BOARD SCRIPT.js [--out FILE] [--replace]
```

Board sheets and flow sheets write 2400px-wide PNGs. Their JSON returns `file`, `width`, `height`, `items` and `palette`. `export --tokens` writes a chosen token format or returns it on stdout. `recipe` runs a [confined JavaScript recipe](recipes.md) with the board and its tokens and returns `result`.

`portfolio` writes a 2400px-wide Creator Portfolio Showcase Poster for up to six non-empty regular boards. Supply comma-separated slugs in display order or use the default selection, which starts with profile pins. The default theme is `light`. The JSON response contains `changed`, `dry_run`, `file`, `width`, `height`, `boards` (selected slugs), `total_boards`, `saves` and `palette`. The counts and palette cover the local library, including private boards, even when you select specific boards. Use `--dry-run` to inspect the selection and dimensions before writing and `--replace` to overwrite an existing PNG.

`styleguide sheet` renders the board's saved style guides as a 2400px-wide Specimen Poster with colors, fonts, type scale, corner radii and spacing. The default theme is `light`. Its JSON returns `changed`, `dry_run`, `file`, `width`, `height` and `items`, the number of style guides. Use `--dry-run` to preview the dimensions and destination, and `--replace` to overwrite an existing PNG.

`pack` takes one board, comma-separated slugs, or `--all` for non-empty regular boards. It writes `DESIGN.md`, `tokens.json` and `references.json`. The default output is `boards/SLUG/pack` inside the library for a single board and `pack` at the library root for combined output. The `pack` response contains `directory`, `files`, `design_md`, `tokens`, `references` and `flows`. Identical reruns report `changed: false`. For a single board, `--publish` also writes `design.md` beside its manifest, where a public node can serve it.

Use `--selection` to compile an ordered set of references from one regular board. Get item IDs and flow slugs with `pour board show BOARD --json`. Pass the entire JSON array as one argument. Choose 1–32 objects, each with exactly one `item_id` or `flow_slug` and optional `use_for` text of up to 512 UTF-8 bytes. A flow includes its ordered screen references.

```sh
pour pack studio --selection '[{"item_id":"ITEM_ID","use_for":"framing, skip color"},{"flow_slug":"onboarding","use_for":"sequence"}]' --require-private --dry-run --json
```

Review `pack.design_md` and `pack.selection`. For a named preview, `pack.review.items` gives each selected item’s ID, title, kind and content hash, including the screens of a flow. Each entry in `pack.review.flows` gives its slug, title and ordered step IDs. These fields describe the same snapshot as the document. `pack.item_ids` lists the included items in first-encounter order, including flow screens, and `pack.flow_slugs` lists the included flows. A dry run without `--out` returns an empty directory value and file list. Selected packs stay local and reject `--publish`, `--all` and multiple board slugs.

To save the reviewed brief, repeat the selection with `--out DIRECTORY` in place of `--dry-run` and use `--if-revision REVISION` with `pack.revision` from the preview. The revision is 64 lowercase hexadecimal characters and works with any eligible output directory. If the revision no longer matches, preview again. Add `--require-private` to require a private source board.

Use a new or empty directory. `DESIGN.md` links to the original files in `media/`, including flow screens. Originals retain any embedded metadata. The brief and `references.json` include the use instructions. Keep the export private and review its contents before sharing. Repeating an identical export returns `changed: false`. Use a new directory for different contents, even with `--replace`.

## Updates

```text
pour update
pour update check
pour update install [--dry-run]
pour update restart
pour update cancel
pour update auto on|off
```

These commands work with the signed Mac app. `pour update` reads the current status without a connection. `check` reads the public feed at [wlkr.si/release/pour](https://wlkr.si/release/pour/desktop/stable.json). With the window open, `install` downloads and verifies the update and returns `phase: "ready"`. `restart` applies it once Pour is idle and opens the new version. `cancel` stops a download or discards a ready update. With the window closed, `install` completes the update and returns `phase: "updated"`. It restarts the local service if it was running.

| `phase` | Meaning |
| --- | --- |
| `idle`, `current` | Not checked yet, or no newer version. |
| `checking`, `downloading` | Work in progress. |
| `available` | `available` holds the new version. Pour can install it. |
| `notify` | This copy is managed elsewhere. Read `command` or `notes_url`. |
| `ready`, `waiting`, `applying` | Downloaded, waiting for Pour to become idle, or restarting. `message` names what Pour is waiting for. |
| `updated` | Installed with the window closed. |

`method` is `direct` for the notarized app from the ZIP in a folder you can write to. Only a direct copy replaces itself. `brew` updates come from Homebrew, `installer` updates from `curl -fsSL https://pour.sh/install | sh`, and `unknown` covers every other copy. `outcome` records the last attempt, including `restored` when a new version didn’t start and the earlier one came back. `outcome.restart` lists MCP servers and nodes still running the earlier version. Downloads and state live in `$POUR_HOME/run/update/`.

`install` returns `busy` with exit code 4 while another Pour command or a save is running. `restart` returns `refused` when no update is ready.

## Desktop window

```text
pour shot OUTPUT.png [--page PAGE] [--theme dark|light] [--size WIDTHxHEIGHT] [--step ACTION]... [--tree] [--replace]
pour window show [PAGE] [--page PAGE] [--theme dark|light] [--size WIDTHxHEIGHT]
pour window close
pour window shot OUTPUT.png [--replace]
pour window tree
pour window press CONTROL_KEY
pour window drop CONTROL_KEY FILE [FILE ...]
pour window type TEXT
pour window key CHORD
pour window scroll PIXELS
pour window wait TEXT
```

Pages are `wall`, `pinboard`, `flows` and `discover`. `shot` renders offscreen. Each `--step` is a quoted action such as `"press tab-flows"`. `--tree` includes the rendered text tree. `window show` opens the installed Rune app inactive and starts the daemon if needed. `window tree` reports stable control keys for `press`, and `window wait` waits up to 10 seconds for text. The live inspector uses `$POUR_HOME/run/window.sock`.

Use `pour window drop wall-drop FILE [FILE ...]` on the Mac Wall to open the file review. Relative paths are resolved from the terminal’s working directory. Pass a Saved JSON export on its own to open the import review. Follow with `pour window tree --json` to inspect the dialog before confirming.

## Daemon socket protocol

```text
pour daemon
pour start
pour stop
```

`daemon` runs in the foreground. `start` launches it in the background and waits for the socket. `stop` requests shutdown and waits for the socket to close. These commands report `running` and `changed`. The library daemon listens on the Unix socket `$POUR_HOME/run/pour.sock` with mode `0600`.

Open a new connection for each request. Send one UTF-8 JSON object with a newline terminator. `args` is an array of CLI arguments with the command first. Preserve argument boundaries, including spaces within a single value.

```json
{"args":["history","--board","studio","--limit","10"]}
```

To list the onboarding board’s public flows over the same socket, send `{"args":["public-flows","@mono/mobile-onboarding-flow"]}`. For `repour`, use separate array entries for `--flow`, `--flow-revision`, their values and `--require-private`.

Preview a selected design brief with `{"args":["pack","studio","--selection","[{\"flow_slug\":\"onboarding\",\"use_for\":\"sequence\"}]","--require-private","--dry-run"]}`. To save it, pass `--if-revision`, its revision, `--out` and the directory as separate entries in the request and omit `--dry-run`.

Preview a private bookmark with `{"args":["link","https://example.org/reference","--dry-run"]}`. Apply it by omitting `--dry-run`.

The reply is one newline-terminated JSON object with the command's result, such as `{"events":[]}`, or a problem with `code`, `message` and `changed`. The daemon limits requests to 64,000,000 bytes and uses a three-second read timeout. `pour stop` sends the literal `{"args":["stop"]}` frame and receives `{"running":false,"changed":true}`.

Supported command groups are `version`, `status`, `history`, `trash list`, `profile`, `snapshot`, `sheet`, `deck`, `portfolio`, `diff`, `board` (including `board edit`), `dedupe`, `doctor`, `tag`, `section`, `palette`, `palette-diff`, `theme`, `contrast`, `harmony`, `cluster`, `related`, `stats`, `digest`, `facets`, `audit`, `verify-node`, `move`, `copy`, `bundle create`, `color`, `font`, `sample`, `import --from pour`, `import --css`, `import --tokens`, `starter-pack`, `export BOARD --slideshow`, `export --tokens`, `export --single-file`, `export --pdf`, `export --svg`, `save`, `link`, `note`, `annotate`, `styleguide` (including `styleguide sheet`), `flow`, `item`, `delete`, `restore`, `purge`, `search` (including `search --save-smart`), `similar`, `follow`, `following`, `sync`, `public-flows`, `repour`, `discover` and `pin`. The aliases accept the same arguments as the following forms.

| Socket alias | Command |
| --- | --- |
| `tag_items add` / `tag_items remove` | `tag add` / `tag remove` |
| `list_tags` | `tag list` |
| `rename_tag` | `tag rename` |
| `list_sections` | `section list` |
| `rename_section` | `section rename` |
| `edit_board` | `board edit` |
| `move_item` | `move` |
| `copy_save` | `copy` |

## MCP tools

```text
pour mcp
```

Run the stdio server with the intended `POUR_HOME`. Messages are newline-delimited JSON-RPC 2.0. The server implements `initialize`, `ping`, `tools/list` and `tools/call`. Initialization accepts protocol versions `2024-11-05`, `2025-03-26`, `2025-06-18` and `2025-11-25`, and defaults to `2025-11-25`. Valid notifications have no reply. `tools/list` returns the same tools as `pour describe --json` under `mcp.tools`.

```json
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"library_history","arguments":{"board":"studio","limit":10}}}
```

Tool results carry `structuredContent`, a `content` array with the same payload as JSON text and `isError`. Engine errors set `isError: true` and put the problem object in `structuredContent`. Protocol errors use JSON-RPC `error`. These include `-32700` for parse errors, `-32600` for invalid or oversized requests, `-32601` for unknown methods and `-32602` for unknown tools or invalid tool arguments. Request frames are capped at 1,048,576 bytes.

Tool arguments are objects. The integer fields are `cols`, `count`, `days`, `groups`, `limit`, `min_width`, `page`, `pages` and `threshold`. The boolean fields are `all`, `apply_sections`, `clear`, `cvd`, `dry_run`, `fix`, `force`, `headless`, `include_following`, `mirror`, `mobile`, `palette`, `public`, `replace`, `require_private` and `styleguide`. Use comma-separated strings where the corresponding CLI uses CSV. Unknown fields are rejected.

| Tool | Required | Optional | Operation |
| --- | --- | --- | --- |
| `audit_board` | `board` | `dry_run` | Check board contrast, similar swatches, save metadata and flow integrity. Returns a score, counts, palette checks and findings. |
| `board_theme` | `board` | `out`, `theme`, `replace`, `dry_run` | Derive light and dark semantic tokens and WCAG contrast checks from a local or smart board. Optionally render both previews on a light or dark 1600×900 PNG. |
| `contrast_matrix` | `board` | `out`, `theme`, `replace`, `dry_run` | Grade every foreground and background pair in a local or smart board palette plus Paper and Obsidian. AA counts include AAA. Optionally write a light or dark 1600×900 PNG. |
| `export_board_deck` | `board`, `out` | `format`, `theme`, `replace`, `dry_run` | Export up to ten numbered PNG slides from a local or smart board. Choose portrait (default), square or landscape and dark (default) or light. Preview the output directory and filenames with dry_run. Replace only Pour slides. |
| `export_board_pdf` | `board`, `out` | `theme`, `replace`, `dry_run` | Export a light or dark US Letter lookbook with private previews, quotes and flow storyboards. Preview pages and bytes with dry_run. Limited to 12 pages and 32 MB. |
| `export_board_svg` | `board`, `out` | `theme`, `replace`, `dry_run` | Export a local or smart board as a 1600px light or dark SVG sheet with editable text, swatches and embedded PNG previews. Includes up to 18 items and 16 MB. Preview dimensions and bytes with dry_run. |
| `export_slideshow` | `board`, `out` | `theme`, `force`, `dry_run` | Export a private offline slideshow with a cover, palette, up to 24 saves and flow steps. Preview before overwriting. Limit 32 MB. |
| `export_single_file_board` | `board`, `out` | `theme`, `replace`, `dry_run` | Export a private offline HTML board with embedded previews, notes and flows up to 32 MB. Preview before replacing a file. |
| `inspect_font` | `path` | `out`, `theme`, `replace`, `dry_run` | Read names, license, style flags, monospace status, glyph count and table tags from a local TrueType or OpenType font up to 16 MB. Optionally export a 1600×900 PNG in light or dark. No library required. |
| `inspect_color` | `color` | — | Inspect #rgb, #rrggbb, rgb(...) or hsl(...) without a library. Returns RGB, HSL, OkLab, OkLCh, mood, WCAG contrast and ink, color vision simulations and five harmonies. |
| `sample_image` | `path` | `count` | Read a local PNG, JPEG, WebP or GIF up to 32 MB and 40 million pixels without a library. Returns dimensions, dHash, 1–8 color swatches (default 5), contrast, ink and JPEG camera metadata without GPS. |
| `list_trash` | — | `board` | Inspect deleted boards and items, restore eligibility and conflicts. Optionally filter both lists by board slug. |
| `library_history` | — | `board`, `action`, `limit` | Read recent local changes, newest first. Filter by board slug or action. Limit 1–500, default 50. |
| `list_boards` | — | `board` | List counts and smart filters, or supply board for the resolved contents. |
| `edit_board` | `board` | `title`, `description`, `tags`, `rename`, `dry_run` | Edit a regular or smart board. Rename its slug with snapshots, item trash and profile pins. Empty description or comma-separated tags clear those fields. |
| `export_markdown_vault` | `out` | `board`, `dry_run` | Export one regular board or all regular boards including private originals into a new or empty directory. Preview with dry_run. |
| `save_from_list` | `path` | `board`, `tags`, `section`, `dry_run` | Ingest up to 500 local file paths from a UTF-8 text file. Report duplicates and errors per file. |
| `create_smart_board` | `board` | `query`, `color`, `mood`, `tag`, `kind`, `section`, `orientation`, `camera`, `min_width`, `title`, `description`, `dry_run` | Save a private live search across regular boards. |
| `dedupe` | — | `board`, `threshold` | Group visual duplicates by dHash (0–64, default 6) and palette. |
| `create_backup` | `out` | `replace`, `dry_run` | Write a private .pourbackup archive of the library, including history and snapshots. Preview before replacing a file. |
| `verify_backup` | `path` | — | Check backup contents, sizes, SHA-256 hashes and original references without writing files. |
| `restore_backup` | `path`, `into` | `dry_run` | Verify the archive and restore into a new or empty directory. Rebuild thumbnails and the index. Preview first. |
| `doctor` | — | `fix`, `dry_run` | Check media, trash and index. Set fix to restore previews and index. |
| `list_tags` | — | `board` | Count item tags across regular boards or one board. |
| `list_sections` | — | `board` | Count named sections across regular boards or one board. |
| `rename_tag` | `old`, `new` | `board`, `dry_run` | Rename or merge an item tag across regular boards. Preview with dry_run. |
| `rename_section` | `old`, `new` | `board`, `dry_run` | Rename an item section across regular boards. Preview with dry_run. |
| `cluster_board` | `board` | `groups`, `by`, `apply_sections`, `replace`, `dry_run` | Group visual saves deterministically by color or visual hash. Choose 3–6 groups (default 4). Preview apply_sections with dry_run. Replace includes previously named sections. |
| `related_boards` | `board` | `include_following`, `limit` | Rank local boards by palette, tags and visual similarity. Optionally include cached followed boards and limit the result count. |
| `library_facets` | — | `board`, `dry_run` | Count kinds, sections, tags, domains, cameras, orientations and moods across the library or one local or smart board. Includes library-wide board visibility counts. Sorted by count then value. |
| `library_digest` | — | `days`, `out`, `theme`, `replace`, `dry_run` | Summarize local saves, boards, flows, tags, domains, colors and highlights over the last 1–365 days (default 7). Optionally write a 1600×900 PNG in light or dark. Includes private saves. Preview with dry_run. |
| `library_stats` | — | `board`, `public`, `out`, `theme`, `replace`, `dry_run` | Summarize regular boards or one board. Set public to preview only published data without storage or snapshots. Optionally export a light or dark 1600×900 taste card PNG with creator, top tags and source domains. |
| `color_harmony` | `source` | `scheme`, `board` | Build an OkLCh harmony from a #rrggbb source or board slug and find three close visual saves per color. Choose complementary (default), analogous, triadic, split or ramp. Limit matches with board. |
| `simulate_palette_cvd` | `board` | `count`, `theme`, `out`, `replace`, `dry_run` | Simulate protanopia, deuteranopia and tritanopia on a local or smart board. Inspect collapsed color pairs or export a 1600×900 four-row PNG. |
| `diff_palettes` | `board_a`, `board_b` | `out`, `theme`, `replace`, `dry_run` | Compare local, smart or cached @handle/board palettes offline. Returns symmetric OkLab distance, similarity, B minus A deltas, shared moods and nearest matches both ways. Set out for a 1600×900 PNG in light (default) or dark theme. |
| `library_palette` | — | `count`, `cvd`, `out`, `theme`, `replace`, `dry_run` | Combine all local regular boards, including private boards, into 1–8 OkLab swatches (default 6). Set cvd for color vision simulations and collisions (default 5). Optionally export a 1600×900 PNG in light or dark. |
| `extract_palette` | `source` | `count`, `theme`, `out`, `replace`, `dry_run` | Get 5–8 OkLab swatches, mood, contrast and ink for a board slug or image path. Optionally render a light or dark 1600×900 PNG. |
| `tag_items` | `action`, `board`, `ids`, `tags` | `dry_run` | Apply action add or remove to comma-separated ids and tags. |
| `annotate_save` | `board`, `item_id` | `text`, `clear`, `dry_run` | Record why a reference was saved. Supply text (1–2048 bytes) or set clear to true. Captions on public boards are public. |
| `copy_save` | `item_id`, `from`, `to` | `section`, `dry_run` | Copy a save, note or style guide between regular boards. Keep the source cover and flows, and reuse the original file. |
| `move_item` | `item_id`, `from`, `to` | `section`, `dry_run` | Move an item, clearing source cover and flow links. Preview first. |
| `promote_search_smart_board` | `board` | `query`, `title`, `color`, `mood`, `tag`, `kind`, `section`, `orientation`, `camera`, `min_width`, `dry_run` | Save a ranked library search as a new private smart board. Supply the destination board slug and at least one query or filter. Preview the resolved board and match count with dry_run. |
| `search_saves` | — | `query`, `color`, `board`, `tag`, `kind`, `section`, `mood`, `sort`, `orientation`, `camera`, `min_width`, `limit` | Rank references by all query terms, including typos. Filter by camera, portrait, landscape or square orientation, and limit the result count. |
| `export_portfolio_sheet` | `out` | `boards`, `theme`, `replace`, `dry_run` | Export a 2400px creator PNG with up to six boards. Supply comma-separated slugs in display order or start with pins. Includes private library totals and palette. Preview with dry_run. |
| `export_sheet` | `board`, `out` | `theme`, `cols`, `palette`, `replace`, `dry_run` | Render a 2400px board PNG. Choose light or dark, 3–5 columns and optional palette. Preview with dry_run. |
| `export_styleguide_sheet` | `board`, `out` | `theme`, `replace`, `dry_run` | Export a board’s style guides as a 2400px PNG specimen of colors, typography, corner radii and spacing. Choose light or dark. |
| `export_flow_sheet` | `board`, `flow`, `out` | `theme`, `cols`, `replace`, `dry_run` | Render a 2400px storyboard PNG with numbered screens and palette. Use a flow slug and 3–5 columns. |
| `create_snapshot` | `board`, `name` | `note`, `replace`, `dry_run` | Save a board snapshot under a unique slug of up to 64 characters. |
| `list_snapshots` | `board` | — | List a board's snapshots in name order. |
| `diff_snapshot` | `board`, `name` | — | Compare the saved snapshot with the current board, including palette changes. |
| `restore_snapshot` | `board`, `name` | `dry_run` | Restore the board, flows and visibility after checking originals and backing up changes. Preview first. |
| `profile` | — | `display_name`, `bio`, `website`, `pin_boards`, `dry_run` | Read or update the creator profile. Pin comma-separated board slugs. Empty strings clear fields. |
| `import_css_styleguide` | `path`, `board` | `title`, `tags`, `section`, `dry_run` | Import a local CSS or Tailwind v4 file up to 4 MB as a style guide. Creates a local board if absent. Preview with dry_run. |
| `import_dtcg_tokens` | `path`, `board` | `title`, `tags`, `section`, `dry_run` | Import a local W3C DTCG JSON file up to 4 MB and 16 levels deep as a style guide. Creates a local board if absent. Preview with dry_run. |
| `import_moodboard` | `from`, `path`, `board` | `dry_run` | Import a local arena JSON, markdown or feed (Atom or RSS) file and bundled images offline. Preview with dry_run. |
| `search_visual` | — | `query`, `item_id`, `board`, `tag`, `kind`, `section`, `mood`, `sort` | Find local references by text or a similar item_id. Filter by board, tag or kind (save, note, flow, styleguide), mood or section. |
| `search_by_color` | `color` | `board`, `tag`, `kind`, `section`, `mood`, `sort` | Find local references closest to all comma-separated hex colors in OkLab. |
| `get_flow` | `board`, `slug` | — | Read a board's ordered screen IDs, names, captions and interactions. |
| `save_item` | `source` | `board`, `title`, `caption`, `source_url`, `tags`, `kind`, `section`, `dry_run` | Save a trusted file path or HTTP(S) URL into a board. Use comma-separated tags and optional kind styleguide. |
| `save_link` | `url` | `board`, `title`, `caption`, `dry_run` | Save an HTTP(S) URL as a private bookmark without contacting the site. Omit the board for private Inbox. |
| `crawl_flow` | `url`, `board`, `flow` | `routes`, `pages`, `mobile`, `dry_run` | Capture up to 12 same-origin screens and a merged style guide. Use comma-separated paths for routes. |
| `diff_boards` | `board_a`, `board_b` | `out`, `theme`, `replace`, `dry_run` | Compare local or cached @handle/board references. Supply out for a 2400px PNG poster in light or dark. |
| `clip_url` | `url`, `board` | `title`, `tags`, `section`, `flow`, `styleguide`, `headless`, `dry_run` | Capture a public page with isolated headless Chromium. Optionally extract computed styles or append a flow step. |
| `save_note` | `text`, `board` | `author`, `caption`, `source_url`, `tags`, `section`, `dry_run` | Save a quote or typography note on a board. |
| `board_cover` | `board`, `item_id` | `dry_run` | Select a picture or note as a board cover. |
| `create_starter_pack` | `out`, `title` | `description`, `handles`, `replace`, `dry_run` | Export 1–50 followed peers to a shareable JSON file. Optionally select comma-separated handles. Review the list before sharing. |
| `follow_starter_pack` | `path` | `mirror`, `dry_run` | Follow peers in a local Starter Pack and report individual failures. Dry runs also contact nodes. Enable mirror for verified originals. |
| `follow_node` | `node` | `registry`, `mirror`, `dry_run` | Cache public boards from a URL or @handle. Enable mirror to retain verified originals offline. |
| `sync_peers` | — | `mirror`, `dry_run` | Refresh followed boards. Enable mirror to download and verify all originals. |
| `following_status` | — | — | Read peer sync times, errors and offline media counts. |
| `following_recent` | — | `limit` | Read recent public visual saves from the local follow cache. Uses the `following --recent --json` response in `structuredContent`. |
| `verify_node` | `node` | `registry` | Audit a live node or @handle including public boards, feed, PNG and sampled media. |
| `discover_public` | — | `query`, `page`, `tag`, `color`, `mood` | Browse or search public images through the configured registry. Pages start at 1. Read `boards[].items` for the actual IDs and hashes. |
| `public_flows` | `reference` | `registry`, `handle` | List public flows with ordered steps, media hashes and revisions. Pass `handle` for a direct board URL. |
| `repour` | `ref` | `into`, `registry`, `handle`, `hash`, `flow`, `flow_revision`, `require_private`, `dry_run` | Copy a public board, item or flow. For one flow use its slug, the reviewed revision and `require_private: true`. `structuredContent.flow` gives the source sequence and `local_slug`. For one picture or style guide use its ID and hash and read `structuredContent.source`. `board.items` is the destination’s item count. |
| `compile_design_md` | — | `board`, `all`, `selection`, `if_revision`, `require_private`, `out`, `replace`, `dry_run` | Compile DESIGN.md, tokens and references. Pass `board` as a slug or comma-separated slugs, or set `all` for non-empty regular boards. With `selection` use one regular board and pass the selection array as a JSON string. Use `pack.revision` as `if_revision` to guard the save and `require_private: true` to require a private source board. To save selected originals, supply `out` with a new or empty directory. |
| `status` | — | — | Inspect this library, item counts, daemon and window state. |

The search tools return `total` and `results`, with at most 20 returned hits by default. An explicit `search_saves.limit` applies before `total` is calculated. `dedupe` returns `clusters` of references with `board`, `id` and `title`. `list_boards` without `board` gives summaries with `slug`, `title`, `visibility`, `cover_item_id`, `items`, `flows` and `smart` when applicable. `repour` returns a board summary.

To keep one flow, call `public_flows` with `reference`, then preview `repour` with `ref`, `flow`, `flow_revision`, `require_private: true` and `dry_run: true`. After review, apply with the same revision and call `get_flow` with `board` and `slug` from `structuredContent.board.slug` and `structuredContent.flow.local_slug`.

The history, harmony, cluster, related, stats, facets, color inspection, image sampling, library digest, library palette, palette simulation, palette diff, backup, board edit, audit, board theme, contrast matrix, deck export, PDF export, SVG export, slideshow export, single-file HTML export, search promotion, font inspection, vault export, batch save, copy, trash, portfolio and Starter Pack tools use their corresponding CLI response shapes in `structuredContent`. For backup verification and restoration, the MCP `path` is the input archive.

`save_link` returns the same `changed`, `dry_run` and `item` fields as `pour link` in `structuredContent`. Use `dry_run: true` to preview the bookmark.

`import_css_styleguide` and `import_dtcg_tokens` return the token-import receipt in `structuredContent`. Use `dry_run: true` to preview the style guide before saving it.

## Environment variables

| Variable | Purpose |
| --- | --- |
| `POUR_HOME` | Selects the library root. Defaults to `$HOME/.pour`. Set the same root for the CLI, daemon and MCP server. Use a separate root for registry state. |
| `POUR_REGISTRY` | Sets the registry origin. Reads default to `https://pour.sh` and writes to `http://127.0.0.1:4191`. For Clerk writes, explicitly set the canonical HTTPS origin and provide a session. |
| `POUR_TRUST_PROXY` | Set to `1` on a loopback registry behind a trusted reverse proxy that controls the last `X-Forwarded-For` address. This mode refuses `--public`. |
| `POUR_CHROMIUM` | Overrides the Chromium or Chrome executable used for headless capture. |
| `POUR_JOBS` | Sets build parallelism for repository tooling. `tools/check` defaults to four jobs and forwards the value to Blood and Cargo Clippy. |
| `RUNE_OPEN_INACTIVE` | The Pour launcher sets it to `1` so the Rune window opens inactive. |
| `POUR_UPDATE_URL` | Selects a loopback release feed such as `http://127.0.0.1:8791/release` for a rehearsal. Other addresses are ignored. Every signature and version check still applies. |
| `POUR_APP` | Selects a custom Rune app executable for `window show` and `shot`. |
| `POUR_WEB` | Selects the web asset directory for serving or static export. |
| `POUR_CAPTURE_ADAPTER` | Selects the capture adapter script. The default is the installed `engine/capture.mjs`. |
| `POUR_SESSION` | Supplies a Clerk session token for authenticated CLI registry calls. |
