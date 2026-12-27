# Pour workflows

Run the examples from a Pour checkout with `pour` and `jq` on your `PATH`. Use the same shell for the examples so they can share a disposable library. The sample inputs live in the checkout and the outputs go into a temporary directory.

```sh
work=$(mktemp -d)
export POUR_HOME="$work/library"
pour init
pour status --json
```

## Keep a page address privately

On the Mac Wall, choose **Save a link** if the Wall is empty or **+ Save → Link**. Paste one HTTP or HTTPS address into **Web address**. Add a title or caption if you like, choose **Inbox** or another private board, then choose **Save link**. You can also drop a Finder `.webloc` file on the Wall by itself. A browser drag works when it supplies the address as plain text. For other drags, copy and paste the address.

Pour keeps the address and your notes on the Mac without visiting the site. Save the same address to that board again and the original title and caption stay intact. Select the bookmark on the Wall and click its address under **Link** in the inspector to copy it. To keep a screenshot or quote from the page, use the [Clipper capture tools](clipper.md).

From the terminal, preview and then save to private Inbox. Add `--board SLUG` to both commands for an existing private board. Check `item.source_url` in the receipt.

```sh
pour link "https://example.org/reference" --title "Print reference" --dry-run --json
pour link "https://example.org/reference" --title "Print reference" --json
```

For MCP, see [Save a private bookmark](https://pour.sh/docs/agents.html#save-link).

## Find and keep one public picture

Search the public registry for **claim a handle**. The `--items` flag finds pictures. Omit it to search public board listings, or run `pour search` to search your local library offline.

```sh
pour discover --items "claim a handle" --json > "$work/matches.json"
jq -r '.boards[] as $board | $board.items[] |
  [$board.handle, $board.slug, $board.node_url, .id, .hash, .title] | @tsv' "$work/matches.json"
```

Open **Claim a handle** on [@mono’s site](https://mono.pour.sh/b/mobile-onboarding-flow/?item=4cb49e28a71590bd) and review the picture and credit. Use the exact site and handle you trust. The example reads the hash when the listing has one result for that site, handle, board and picture ID.

```sh
origin=https://mono.pour.sh
handle=mono
board=mobile-onboarding-flow
id=4cb49e28a71590bd
ref="$origin/b/$board/$id"
unset hash
if hash=$(jq -er --arg site "$origin" --arg handle "$handle" --arg board "$board" --arg id "$id" '
  [.boards[]
   | select(.node_url == $site and .handle == $handle and .slug == $board)
   | .items[] | select(.id == $id)]
  | select(length == 1) | .[0].hash
' "$work/matches.json"); then
  pour repour "$ref" --handle "$handle" --hash "$hash" --require-private --dry-run --json
fi
```

Match the preview’s top-level `source` to the reviewed creator, site, board and item ID. If the match is missing or the site has moved, review the current source before continuing. Once the preview confirms the source and private destination, use the same address, handle and hash to save.

```sh
pour repour "$ref" --handle "$handle" --hash "${hash:?Review one picture first}" --require-private --json
pour following --status --json
pour search "claim a handle" --board inbox --json
```

Check the returned `source` again. `changed: false` means the copy was already in Inbox. Use `--into SLUG` in both commands for an existing private board. The saved picture works offline with its source credit. A changed hash is refused.

If you already follow the creator in this library, you can start with `pour following --recent --json` while offline. Each result gives the cached site, handle, board slug, and the picture’s ID and hash. Go online to review the picture from the trusted site and preview the same pinned repour. Keeping a picture needs no follow.

Over MCP, start with `discover_public` or `following_recent`. Pass the trusted item URL as `ref` to `repour` with `handle`, `hash` and `require_private: true`. Preview with `dry_run: true` and check `structuredContent.source` on preview and apply. The [agent guide](https://pour.sh/docs/agents.html#public-search) has the arguments.

## Keep and share one public flow

Open [First run by @mono](https://mono.pour.sh/b/mobile-onboarding-flow/?flow=onboarding) while signed out. **Present** walks through the five screens. **Share flow** copies a link or text brief for this sequence. Choose **Save flow**, check @mono’s credit and the order from **Welcome** to **Ready**, then choose a private board in the browser or enter **First impressions** and choose **Create and save**. Open the board in [Saved](https://pour.sh/discover?view=saved). Clearing browser site data removes the collection, so download a copy to keep it.

In **Share board**, leave every reference checked for a whole-board handoff.

- **Download visual brief** saves one HTML file you can open offline. Add an introduction if you like. The file includes embedded previews, captions, available palettes, source links and credits. A flow contributes its ordered steps and a saved board link contributes its cover. The browser needs a connection to verify the sources and prepare the file. If a source or preview is unavailable, fix the reference or retry the download.
- **Copy brief** gives an agent text with links, credits and flow annotations. Ask it to compare **Import saves** and **Ready** and describe what an empty library should show after the person skips importing.
- **Download JSON** keeps the Saved board’s references for transfer to a local library. On Mac, drop the file on the Wall or choose **⌘K → Import from web**, review the board and choose **Import to private boards**. Import numbered parts one at a time. The import retrieves originals from their current public sources. Imported screens work offline in **Flows**.

To import the same JSON from the CLI, set `file` to the download path. Review the offline preview, then apply while online. Check `failed` and `errors` in the receipt and use the returned board slug to open the flow.

```sh
file="$HOME/Downloads/pour-references-first-impressions.json"
pour import "$file" --from pour --dry-run --json
pour import "$file" --from pour --json
```

To go directly from the creator’s board to the library, use the [exact flow commands](cli.md#keep-an-exact-public-flow). On Mac, choose **Flow** on the board in **Discover → Community**, check the sequence and private destination, then choose **Save flow**.

## Brief an agent with selected references

Try [Rainkeep](https://pour.sh/rain) and open its brief to find the Hiroshige print, the type guide and the Fieldnote flow. Save those references into the same browser board, or choose three of your own. In **Saved → Share board**, choose **Clear selection** and check those three references. In **Use for (optional)**, give the print `framing`, the style guide `type` and the flow `progression`. Leave the other saves unchecked.

Use **Copy brief** for agent text or **Download visual brief** for offline HTML with previews and credits. Both include the notes, which clear when you close the dialog. **Download JSON** carries just the checked sources for import, including the flow’s steps.

On Mac, open one regular private board on the Wall. Choose **Select**, pick your saves and choose **Design brief** (**Brief** in a narrow window). Add optional **Use for** notes and choose **Add flow** under a flow if you need its sequence. Use **Up** and **Down** to set the order, then choose **Preview**. Check each thumbnail and title beside your direction. A flow is one selection and can contain several pictures. Choose **Show DESIGN.md** to inspect the exact text or **Edit** to change your instructions. Choose **Save brief** when ready. Find the saved folder under `exports/` in your library. For a whole-board handoff, use **Share → Export Markdown with originals**.

Use `pour board show BOARD --json` to find item IDs and flow slugs in one regular board. Replace `BOARD`, `PRINT_ID`, `GUIDE_ID` and `FLOW_SLUG` below. Review `pack.selection` and `pack.design_md` in the dry run. Replace `REVISION` with the returned `pack.revision` and choose a new or empty directory. The commands below require a private board and stop if the selection has changed.

```sh
selection='[{"item_id":"PRINT_ID","use_for":"framing"},{"item_id":"GUIDE_ID","use_for":"type"},{"flow_slug":"FLOW_SLUG","use_for":"progression"}]'
pour pack BOARD --selection "$selection" --require-private --dry-run --json
pour pack BOARD --selection "$selection" --require-private --if-revision REVISION --out NEW_DIR --json
```

An exact repeat leaves the folder as it is. If the contents would differ, choose a new directory even with `--replace`.

Over MCP, call `compile_design_md` with `board`, the same JSON string as `selection` and `dry_run: true`. Review `pack.selection` and `pack.design_md`, then call again with `out` and the reviewed `if_revision` set and `dry_run` omitted. Set `require_private` on both calls for a private board.

A selected brief saved on Mac or through the CLI or MCP includes `DESIGN.md`, `tokens.json`, `references.json` and originals in `media/`, including the chosen flow’s screens. `DESIGN.md` links to those files. Treat the folder as private and check it before sharing. Originals retain embedded metadata.

## 1. Migrate an existing library

Choose a regular board for each source so you can review the results separately. The examples cover a folder of images, an Eagle `.library`, an Are.na channel JSON export, a Markdown moodboard, an Atom or RSS XML file and a Netscape bookmarks HTML export. Substitute your files for the samples and keep any bundled media beside its export at the original relative paths.

```sh
demo=examples/demo
pour board create references --title "Visual references"
pour board create eagle-library
pour board create arena-channel
pour board create moodboard
pour board create feed-archive
pour board create bookmarks

pour import "$demo/assets/editorial-objects" --from folder --board references --dry-run --json
pour import "$demo/migrations/sample.library" --from eagle --board eagle-library --dry-run --json
pour import "$demo/migrations/arena-channel.json" --from arena --board arena-channel --dry-run --json
pour import "$demo/migrations/moodboard.md" --from markdown --board moodboard --dry-run --json
pour import "$demo/migrations/feed.xml" --from feed --board feed-archive --dry-run --json
pour import "$demo/migrations/bookmarks.html" --from bookmarks --board bookmarks --dry-run --json
```

Review `imported` and `duplicates` in each preview. Folder and Eagle imports can populate sections and tags. The Are.na, Markdown and feed importers read local files and bundled media offline. Feed imports require a private or local board. Bookmarks become notes with source URLs and folder tags.

```sh
pour import "$demo/assets/editorial-objects" --from folder --board references --json
pour import "$demo/migrations/sample.library" --from eagle --board eagle-library --json
pour import "$demo/migrations/arena-channel.json" --from arena --board arena-channel --json
pour import "$demo/migrations/moodboard.md" --from markdown --board moodboard --json
pour import "$demo/migrations/feed.xml" --from feed --board feed-archive --json
pour import "$demo/migrations/bookmarks.html" --from bookmarks --board bookmarks --json
pour board list --json
```

Compare the board counts with the import receipts. Repeating an import keeps the metadata already stored for duplicates.

## 2. Capture and polish a UI flow

Use the [Clipper](clipper.md) for screens that require clicks or sign-in. Create a board in your library, then start the server in a second shell with `POUR_HOME` set to the same library path reported by `pour status --json` above.

```sh
pour board create ui-studies --title "UI studies"
```

```sh
pour serve --port 4190
```

In the Clipper, select **UI studies**, open **Flow recorder**, and start a flow named **Signup walkthrough**. Capture each screen in order, add a screen name, caption and interaction, then choose **Finish flow**. Return to the first shell to capture public routes.

For public routes, use headless capture with Node.js 22 or newer and Chrome or Chromium. Set `site` and the route list to your site's HTTPS origin and paths. This captures the routes in order at mobile viewport size and saves a combined style guide. Use a fresh slug for a changed crawl.

```sh
site=https://design.example.org
pour crawl "$site" --board ui-studies --flow signup-mobile --routes /,/signup,/welcome --mobile --json

first_step=$(pour flow show ui-studies signup-mobile --json | jq -er '.flow.steps[0].item_id')
pour flow edit-step ui-studies signup-mobile --index 0 --item "$first_step" \
  --screen-name "Start" --caption "The first screen introduces the service."
pour flow sheet ui-studies signup-mobile --out "$work/signup-storyboard.png" --cols 3 --theme light --json
```

Flow indices start at zero. The item ID guards against editing a different step if the order changed. Open `signup-storyboard.png` and check the order, captions and crops on the 2400-pixel-wide poster. To render the Clipper recording, use its saved flow slug in the sheet command.

### Make a flow from files on Mac

Drop several screenshots on the Wall or choose **+ Save → Choose files…**. Check the list and pick Inbox or another private board. Confirm the save and check the saved, duplicate and failed counts. **Retry** processes failed files. **New flow** starts with the saved screens in review order, using each saved image once. Edit the steps in **Flows**.

To open the same review from a terminal, show the Wall and send the files to `wall-drop`. Replace the example paths with your screenshots.

```sh
pour window show wall --json
pour window drop wall-drop ./welcome.png ./signup.png ./ready.png --json
pour window tree --json
```

The tree exposes `save-files`, `draft-destination`, `submit-draft` and `save-files-flow` for review, destination, save and flow creation. For writes without the window, use `save --from-list`, `flow create` and `flow add-step` with `--require-private`.

## 3. Curate a growing library

Use the `references` board from the migration. Search ranks matches across the query terms and tolerates misspellings. The example searches for **Clay Study** with a typo and uses the top result's ID for an annotation.

```sh
pour search 'clya study' --board references --kind save --limit 5 --json
item_id=$(pour search 'clya study' --board references --kind save --limit 1 --json | jq -er '.results[0].item.id')
pour snapshot create references before-curation --note "Before captions and color groups"
pour annotate references "$item_id" "The warm clay sits against a neutral ground."
pour cluster references --by color --groups 4 --apply-sections --dry-run --json
```

Check the proposed section names and counts. Apply the grouping to fill empty sections, then create a private smart board that stays current as the library changes. Review dedupe clusters before deciding which saves to keep.

```sh
pour cluster references --by color --groups 4 --apply-sections --json
pour board create warm-studies --smart --kind save --mood warm --title "Warm studies"
pour board show warm-studies --json
pour dedupe --board references --threshold 6 --json
pour snapshot diff references before-curation --json
pour backup create --out "$work/studio.pourbackup" --json
pour backup verify "$work/studio.pourbackup" --json
```

Use the snapshot diff to review changes on the board. Keep the verified backup somewhere private outside the library. It includes private boards and their referenced originals.

## 4. Publish a node and claim `pour.sh/@handle`

Use a separate library for material you intend to publish. Replace `origin` with the site's root HTTPS origin and `handle` with the name you want to claim. Review originals, captions and source URLs before publishing. Pins appear on your public profile when the pinned boards are public.

```sh
export POUR_HOME="$work/publisher"
origin=https://gallery.example.org
handle=gallery
pour init --handle "$handle" --node-url "$origin"
pour board create public-studies --title "Public studies"
pour import examples/demo/assets/editorial-objects --from folder --board public-studies
pour board show public-studies --json
```

```sh
pour board publish public-studies --visibility public
pour profile --display-name "Gallery" --bio "Studies in color and texture." --pin-boards public-studies
```

**Static GitHub Pages.** Export into a new or empty directory. `--strip-exif` removes camera fields and strips JPEG APP1 and APP13 metadata from the exported copies. `--with-sheets` includes `/taste.png` and the board posters. Use the [GitHub Pages workflow](../deploy/github-pages/pour-publish.yml) and the [self-hosting steps](self-hosting.md) to deploy at a domain root with `/.well-known/pour.json` intact.

```sh
pour export --static "$work/public" --strip-exif --with-sheets
```

**Live node.** Run the server with the publishing library selected and put it behind HTTPS at `origin` as described in [self-hosting](self-hosting.md). Share `/taste.png` as a summary of your public boards. For embeds, pass a full public board URL, such as `/b/public-studies/` on your origin, as the URL-encoded `url` parameter to `/oembed.json`. oEmbed requires a live node.

```sh
pour serve --port 4190
```

**Claim the handle.** With your node reachable, sign in to the registry. For the CLI, supply your valid Clerk session token through `POUR_SESSION` in the shell and keep it out of logs and source control. Store the returned ownership challenge in the publishing library.

```sh
export POUR_REGISTRY=https://pour.sh
claim_token=$(pour claim "@$handle" --node-url "$origin" --json | jq -er '.claim_token')
pour init --handle "$handle" --node-url "$origin" --claim-token "$claim_token"
```

Make the updated `/.well-known/pour.json` available at your origin before verifying. For GitHub Pages, re-export into a fresh directory and redeploy from the updated publishing library. For a live server, update the library it serves through your deployment setup. The ownership challenge is published in the manifest. The Clerk session token is private.

```sh
pour verify "@$handle" --node-url "$origin" --json
POUR_HOME="$work/viewer" pour init
POUR_HOME="$work/viewer" pour follow "@$handle" --mirror --json
POUR_HOME="$work/viewer" pour following --status --json
```

Open `https://pour.sh/@gallery` with your claimed handle in place of `gallery`. Follow from the separate viewer library to confirm the public boards resolve. Mirroring keeps verified originals available offline as well as board records and previews. A direct follow by the site's HTTPS origin also works before you claim a handle.

## 5. Generate design tokens and posters

Use a board with image references and a saved style guide. This example compares `design-system` with `references` from the migration. The `jq` step turns the demo tokens into the string arrays Pour accepts. Use the palette card and the harmony's contrast ratios and nearest saved colors to choose colors to try.

```sh
export POUR_HOME="$work/library"
pour board create design-system --title "Design system"
pour import examples/demo/assets/mono-design-system --from folder --board design-system
jq '{colors: [.colors[]], fonts: [.fonts[]],
     type_scale: [.type_scale | to_entries[] | "\(.key): \(.value.size)px/\(.value.line_height)px, \(.value.weight), \(.value.family)"],
     radii: [.radii | to_entries[] | "\(.key): \(.value)px"],
     spacing: [.spacing | to_entries[] | "\(.key): \(.value)px"]}' \
  examples/demo/styleguides/mono.json > "$work/mono-styleguide.json"
pour styleguide "$work/mono-styleguide.json" --board design-system
pour palette design-system --count 6 --out "$work/palette.png" --json
pour harmony design-system --scheme analogous --board design-system --json
pour styleguide sheet design-system --out "$work/specimens.png" --theme light --json
pour diff references design-system --out "$work/comparison.png" --theme light --json
```

Open the specimen sheet to check the captured type and styles. Use the comparison poster to review palette, typography and image changes side by side.

Run the shipped [Figma tokens recipe](../recipes/figma-tokens.js) to write Tokens Studio JSON. Pour runs [recipes](recipes.md) in confined Psychoscript with access to board data and tokens. The script returns a value and Pour writes the file. Filesystem and network access are unavailable to the script itself.

```sh
pour recipe design-system recipes/figma-tokens.js --out "$work/figma-tokens.json" --json
```

## 6. Connect Pour to a coding agent

Point the agent's stdio MCP configuration at the absolute path to the `pour` executable with `mcp` as its only argument. Set `POUR_HOME` in that server entry to the absolute path of the library the agent should use. Start with a disposable library. The server can read private boards and perform writes.

From the shell, you can check the connection with an initialization request and a `status` tool call. The second response contains `structuredContent` with the library's state. In the agent, likewise ask for `status` before asking it to search or change anything.

```sh
export POUR_HOME="$work/library"
pour mcp <<'JSON'
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"pour-workflow","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"status","arguments":{}}}
JSON
```

For an agent that works from files, export all non-empty regular boards into a design pack and save the installed CLI's agent guide alongside it.

```sh
pour pack --all --out "$work/design-pack" --json
pour skill > "$work/pour-skill.md"
```

Give the agent the guide, `DESIGN.md` for the brief, `tokens.json` for implementation values and `references.json` for source material. Review the files before sharing them because a pack can include private references. See the [CLI and MCP reference](cli.md) for tool arguments and response fields.

## 7. Reversible Trash & Portfolio Poster

Use two boards in the disposable library to try deleting a whole board and a single item.

```sh
export POUR_HOME="$work/library"
pour board create poster-studies --title "Poster studies"
pour board create material-archive --title "Material archive"
pour save examples/demo/assets/editorial-objects/paper-weight.png --board material-archive
item_id=$(pour save examples/demo/assets/editorial-objects/blue-hour.png --board poster-studies --json | jq -er '.item.id')
pour board delete material-archive --json
pour item delete "$item_id" --board poster-studies --json
pour trash list --json
pour trash list --board poster-studies --json
```

The full list shows both deletions. The scoped list shows the item in `poster-studies`. Check that both entries report `restorable: true` and `conflict: false`, then restore them and check the library.

```sh
pour board restore material-archive --json
pour item restore "$item_id" --board poster-studies --json
pour trash list --json
pour doctor --json
```

Preview the selected boards and dimensions, then render both themes. Review the PNG before sharing it because the portfolio can include private boards and its totals and palette describe the local library.

```sh
pour portfolio --out "$work/portfolio-light.png" --boards poster-studies,material-archive --dry-run --json
pour portfolio --out "$work/portfolio-light.png" --boards poster-studies,material-archive --theme light --json
pour portfolio --out "$work/portfolio-dark.png" --boards poster-studies,material-archive --theme dark --json
```

## 8. Accessibility Audit & Single-File Client Handoff

Use a private board in the disposable library. Review the audit score and findings for swatch contrast, missing captions and incomplete flows. Inspect a local font file when you need its family, weight or license metadata.

```sh
export POUR_HOME="$work/library"
pour board create client-handoff --title "Client handoff" --visibility private
pour save examples/demo/assets/editorial-objects/blue-hour.png --board client-handoff \
  --title "Blue Hour" --caption "Compare the cobalt accent with the neutral ground."
pour audit client-handoff --json | jq '{score, counts, palette_checks, findings}'
pour font brand/fonts/geist-400.ttf --json
```

Preview the item count and file size, then write the HTML. Open it in a browser and review the previews, notes and flow captions before sharing. The recipient can open the file offline. Use `--theme dark` for the dark version and `--replace` to regenerate an existing file.

```sh
pour export --single-file client-handoff --out "$work/client-handoff.html" --theme light --dry-run --json
pour export --single-file client-handoff --out "$work/client-handoff.html" --theme light --json
```

## 9. Color-Vision Check & Cross-Board Taste Diff

Use two private boards in the disposable library to compare the colors of two directions. Check `collision_count` and `collisions` for swatches that become hard to distinguish in a simulated view.

```sh
export POUR_HOME="$work/library"
pour board create cobalt-study --visibility private
pour board create vermilion-study --visibility private
pour save examples/demo/assets/editorial-objects/blue-hour.png --board cobalt-study
pour save examples/demo/assets/editorial-objects/kiln-signal.png --board vermilion-study
pour palette cobalt-study --cvd --json | jq '{normal, protanopia, deuteranopia, tritanopia, collisions, collision_count}'
pour palette cobalt-study --cvd --out "$work/cvd-dark.png" --theme dark --json
pour palette cobalt-study --cvd --out "$work/cvd-light.png" --theme light --json
pour palette-diff cobalt-study vermilion-study --json | jq '{similarity, distance, delta_l, delta_c, delta_warm_share, shared_moods, pairs, reverse_pairs}'
```

Review the four rows in each PNG. The diff reports how close the palettes are, along with changes in lightness, chroma and warm-color share from the first board to the second. For a followed board, use its cached `@handle/slug` reference to compare offline.

## 10. WCAG Contrast Matrix & Print PDF Lookbook

Use a private board in the disposable library. Read `best_pair` to find the highest-contrast foreground and background. Each direction counts separately, and the AA count includes AAA. The PNGs mark large-text-only pairs as `AA+`.

```sh
export POUR_HOME="$work/library"
pour board create print-lookbook --title "Print lookbook" --visibility private
pour import examples/demo/assets/editorial-objects --from folder --board print-lookbook
pour note "Compare the neutral grounds and colored accents." --board print-lookbook
pour contrast print-lookbook --json | jq '{swatches, aa_count, aaa_count, best_pair}'
pour contrast print-lookbook --out "$work/contrast-dark.png" --theme dark --json
pour contrast print-lookbook --out "$work/contrast-light.png" --theme light --json
```

Check `pages` and `bytes` in the dry-run before writing. Review the US Letter PDF before sharing because it includes previews and quotes from the private board. If you regenerate an existing file, pass `--replace`.

```sh
pour export --pdf print-lookbook --out "$work/lookbook-light.pdf" --theme light --dry-run --json
pour export --pdf print-lookbook --out "$work/lookbook-light.pdf" --theme light --json
pour export --pdf print-lookbook --out "$work/lookbook-dark.pdf" --theme dark --json
```

## 11. Social Carousel Deck & Facets

Tag the references for a carousel and use facets to see which tags, sections and orientations you have. Save the chosen filter as a smart board so you can check the selection before export.

```sh
pour board create social-carousel --title "Social carousel" --visibility private
pour save examples/demo/assets/editorial-objects/blue-hour.png --board social-carousel --tags carousel --section Objects
pour save examples/demo/assets/editorial-objects/chalk-cast.png --board social-carousel --tags carousel --section Objects
pour facets --json | jq '{tags, orientations}'
pour facets social-carousel --json | jq '{sections, tags}'
pour board create carousel-picks --title "Carousel picks" --smart --tag carousel
pour facets carousel-picks --json | jq '{items, kinds, sections}'
```

Preview the numbered portrait slides, then render them into a new folder. Review the PNGs before posting since the deck can include private saves and notes. Use `--format square` or `--format landscape` for a different size, and `--replace` to regenerate Pour slides in an existing folder.

```sh
pour deck carousel-picks --out "$work/carousel slides" --format portrait --theme light --dry-run --json
pour deck carousel-picks --out "$work/carousel slides" --format portrait --theme light --json
```

## 12. Image Sampling & Weekly Digest

Inspect two local images before saving them. Point `POUR_HOME` at an absent path to try standalone sampling. The camera fixture includes synthetic EXIF. The JSON shows camera details with GPS excluded.

```sh
png=examples/demo/assets/editorial-objects/blue-hour.png
jpeg=examples/demo/migrations/camera-study.jpg
POUR_HOME="$work/no-sample-library" pour sample "$png" --json | jq '{width, height, orientation, dhash, swatches}'
POUR_HOME="$work/no-sample-library" pour sample "$jpeg" --count 3 --json | jq '{orientation, dhash, swatches, exif}'
```

Save the images to a private board and review recent activity across the disposable library. Preview the export before writing the light and dark cards. Review the cards before sharing because they can include private previews, titles, tags and source domains. Use `--replace` to regenerate an existing card.

```sh
export POUR_HOME="$work/library"
pour board create weekly-studies --title "Weekly studies" --visibility private
pour save "$png" --board weekly-studies --tags weekly,color
pour save "$jpeg" --board weekly-studies --tags weekly,photography
pour digest --days 7 --json | jq '{days, saves, boards_touched, flows, top_tags, top_domains, swatches, highlights}'
pour digest --days 7 --out "$work/weekly-light.png" --theme light --dry-run --json
pour digest --days 7 --out "$work/weekly-light.png" --theme light --json
pour digest --days 7 --out "$work/weekly-dark.png" --theme dark --json
```

## 13. Design-System Token Round Trip

Import a small CSS style guide into a disposable library, then export CSS variables, a Tailwind v4 theme and DTCG JSON. Each dry run previews one style guide. The real import creates a fresh board for each format, and `cmp` checks that the re-export is byte-identical.

```sh
export POUR_HOME="$work/token-library"
pour init
cat > "$work/brand.css" <<'CSS'
:root {
  --color-brand: #2349dc;
  --color-paper: #f3f2ef;
  --font-ui: "Inter";
  --radius-control: 8px;
  --spacing-grid: 16px;
}
CSS
pour import --css "$work/brand.css" --board brand-tokens --json

for format in css tailwind dtcg; do
  flag=--css
  extension=css
  if [ "$format" = dtcg ]; then
    flag=--tokens
    extension=json
  fi
  token_file="$work/brand-$format.$extension"
  roundtrip_file="$work/roundtrip-$format.$extension"
  pour export --tokens "$format" brand-tokens --out "$token_file" --json
  pour import "$flag" "$token_file" --board "roundtrip-$format" --dry-run --json
  pour import "$flag" "$token_file" --board "roundtrip-$format" --json
  pour export --tokens "$format" "roundtrip-$format" --out "$roundtrip_file" --json
  cmp "$token_file" "$roundtrip_file"
done
```

## 14. Standalone Color & Palette Comparison

Inspect a color before saving it to a board. Quote the color value in your shell. The report gives perceptual coordinates, WCAG grades against Paper and Obsidian, color-vision simulations and five harmonies.

```sh
POUR_HOME="$work/no-color-library" pour color 'rgb(210, 84, 57)' --json |
  jq '{hex, oklab, oklch, grade_paper, grade_obsidian, cvd, harmonies}'
test ! -e "$work/no-color-library"
```

Compare two private boards. Read `similarity` and both sets of nearest swatch matches, then preview the dark export and write a PNG in each theme. Use `--replace` to regenerate an existing PNG.

```sh
export POUR_HOME="$work/library"
pour board create compare-blue --visibility private
pour board create compare-red --visibility private
pour save examples/demo/assets/editorial-objects/blue-hour.png --board compare-blue
pour save examples/demo/assets/editorial-objects/kiln-signal.png --board compare-red
pour palette-diff compare-blue compare-red --json | jq '{similarity, pairs, reverse_pairs}'
pour palette-diff compare-blue compare-red --out "$work/palette-comparison-dark.png" --theme dark --dry-run --json
pour palette-diff compare-blue compare-red --out "$work/palette-comparison-dark.png" --theme dark --json
pour palette-diff compare-blue compare-red --out "$work/palette-comparison-light.png" --theme light --json
```

## 15. Figma Vector SVG & Search Promotion

Tag two saves, review the ranked search and check `matches` in the dry run. Save the same search as a private smart board that updates when matching saves change.

```sh
export POUR_HOME="$work/library"
pour board create figma-references --visibility private
pour save examples/demo/assets/editorial-objects/blue-hour.png --board figma-references --title "Material in cobalt" --tags figma-study
pour save examples/demo/assets/editorial-objects/chalk-cast.png --board figma-references --title "Material in plaster" --tags figma-study
pour search material --tag figma-study --kind save --json | jq '.results[].item.title'
pour search material --tag figma-study --kind save --save-smart figma-picks --title "Figma picks" --dry-run --json
pour search material --tag figma-study --kind save --save-smart figma-picks --title "Figma picks" --json
```

Preview the width, height, item count and bytes, then write both themes. Bring either SVG into Figma for layout work. The sheet carries vector swatches and SVG text with embedded PNG previews, so review any private material before sharing. Pass `--replace` to regenerate an existing file.

```sh
pour export --svg figma-picks --out "$work/figma-picks-light.svg" --theme light --dry-run --json
pour export --svg figma-picks --out "$work/figma-picks-light.svg" --theme light --json
pour export --svg figma-picks --out "$work/figma-picks-dark.svg" --theme dark --json
```

## 16. Font Spec Card & Library Palette

Preview and write a Font Spec Card from the bundled Geist font. Both commands work with an absent library path.

```sh
POUR_HOME="$work/no-font-library" pour font brand/fonts/geist-400.ttf --out "$work/font-card.png" --theme dark --dry-run --json
POUR_HOME="$work/no-font-library" pour font brand/fonts/geist-400.ttf --out "$work/font-card.png" --theme dark --json
```

Add references on two boards, then read the combined palette and export a color-vision specimen. Review it before sharing because it includes colors from private boards.

```sh
export POUR_HOME="$work/library"
pour board create palette-cobalt --visibility private
pour board create palette-kiln --visibility private
pour save examples/demo/assets/editorial-objects/blue-hour.png --board palette-cobalt
pour save examples/demo/assets/editorial-objects/kiln-signal.png --board palette-kiln
pour palette --all --json | jq '{boards, items, swatches}'
pour palette --all --cvd --out "$work/library-cvd.png" --theme light --dry-run --json
pour palette --all --cvd --out "$work/library-cvd.png" --theme light --json
```

## 17. Client presentation slideshow

Build a private board for a client review. Check the slide count and file size before writing the presentation.

```sh
export POUR_HOME="$work/library"
pour board create client-review --visibility private
pour save examples/demo/assets/editorial-objects/blue-hour.png --board client-review
pour save examples/demo/assets/editorial-objects/kiln-signal.png --board client-review
pour export client-review --slideshow "$work/client-review.html" --theme dark --dry-run --json
pour export client-review --slideshow "$work/client-review.html" --theme dark --json
```

Open `client-review.html` locally. Use the arrow keys to advance or go back, G for the grid, T to switch themes and F for fullscreen. Review the embedded previews and any private notes or flow captions before sending the HTML file. Add `--force` only when you intend to replace it.

## 18. Semantic UI theme

Start with two references. Check the weakest text contrast in each mode, then render a side-by-side specimen and export the board for code and design.

```sh
export POUR_HOME="$work/library"
pour board create ui-theme
pour save examples/demo/assets/editorial-objects/blue-hour.png --board ui-theme
pour save examples/demo/assets/editorial-objects/kiln-signal.png --board ui-theme
pour theme ui-theme --json | jq '.checks | map_values(min_by(.ratio))'
pour theme ui-theme --out "$work/ui-theme.png" --theme dark --json
pour recipe ui-theme recipes/shadcn-theme.js --out "$work/ui-theme.css"
pour recipe ui-theme recipes/figma-variables.js --out "$work/figma-variables.json"
```

Review the CSS under `:root` and `.dark` alongside the Light and Dark values in the Figma JSON. Both recipes derive their own roles from the board palette. Check the exported colors separately before relying on the specimen’s contrast ratios.
