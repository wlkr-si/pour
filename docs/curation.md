# Curating Discover

The studio publishes reference boards through the same node format as any other publisher. A visitor can browse, save a credited reference, or follow a publisher with an empty library. The registry never needs the visitor’s boards to choose a starting mix. See [Discover and the local library](cli.md) and [credits and removals](https://pour.sh/rights).

## Choose a batch

Start with a visual brief and a small contact sheet. Look for distinctive compositions, a range of makers and useful work missing from the current wall. Give particular attention to contemporary typography, editorial design, identities, software interfaces and packaging. Try an increment of 300, with a different brief each run. Keep strong work even if the batch ends up smaller. A new seed changes the order immediately. New work appears when an operator publishes a reviewed edition.

Use open catalogues, official media endpoints or work released by its creator. A directory, search engine, social post or screenshot can lead to an original. It cannot establish permission to host the image. Check the actual image, the licence version and any third-party exceptions. The studio intake accepts documented public domain, CC0, CC BY and CC BY-SA works. The separate Uiverse importer also accepts one pinned MIT collection with its full notice. Preserve attribution, share-alike terms, source links and changes on derivatives. Hold ambiguous rights, noncommercial and no-derivatives terms, unresolved claims, AI filler, unsafe subjects and thin variations. Check [Creative Commons attribution guidance](https://wiki.creativecommons.org/wiki/Recommended_practices_for_attribution) and [Commons reuse guidance](https://commons.wikimedia.org/wiki/Commons:Reusing_content_outside_Wikimedia).

For each candidate keep a JSON line with the original title, maker, year if known, provider (`source`), canonical work page (`url`), public image endpoint (`src`), `license`, `license_url`, item-specific `evidence`, `board`, `section` and a `tags` array. Preserve the requested `credit` and describe any additional `changes`. Use a public link for one work, never a tracking or signed URL. The [studio plan](../deploy/curate/studio.json) maps source hosts to reviewed terms and incoming groups to boards. Review every new host and every exception. A host entry alone cannot attest to the rights for a particular work.

## Prepare a separate archive

Run these commands from the checkout on a Linux collection host with the compiled Pour CLI, Node 24 and Python 3.14. PDF and SVG conversion also uses Poppler, librsvg and bubblewrap with an isolated filesystem and network. Keep the archive on private storage outside the checkout and outside any library, web root or personal sync. Only use public materials. Preserve receipts and decisions for later corrections.

```sh
umask 077
export REPO="$PWD"
export POUR_BIN="$REPO/build/pour"
export TOOLS="$REPO/deploy/curate"
export ARCHIVE="$HOME/pour-curation"
export HF_HOME="$HOME/.cache/huggingface"
export OPENBLAS_NUM_THREADS=2 NUM_THREADS=2
mkdir -p "$ARCHIVE"
cd "$ARCHIVE"
python3 -m venv venv
. venv/bin/activate
python -m pip install -r "$TOOLS/requirements.txt"
hf download Xenova/clip-vit-base-patch32 --revision 6b7c523703ae26e39be4b03774966f8571c7f523 \
  preprocessor_config.json tokenizer.json onnx/vision_model_quantized.onnx onnx/text_model_quantized.onnx
```

The [pinned model](https://huggingface.co/Xenova/clip-vit-base-patch32/tree/6b7c523703ae26e39be4b03774966f8571c7f523) runs locally. Neither private libraries nor visitor actions go to an embedding service. Keep the model cache between runs.

Save a private copy of the registry’s current `moderation.json` in this archive. Never copy reports or sign-in data into it. For a new installation with no prior decisions create that file containing `[]`. For a first catalogue without existing studio boards, create `baseline.json` containing `{"baseline":[]}`. For existing studio boards outside this edition, preserve their unique published hashes (`baseline`), normalized work keys (`baseline_sources`), original digests (`baseline_raw`) and 16-digit hexadecimal perceptual fingerprints (`prior_dhash`). Store the corresponding public images in `prior/HANDLE/previews/HASH.jpg` or `.png`. Keep this baseline separate from the previous edition.

## Find and prepare work

Set a new, short lowercase batch label. Use explicit time windows for reproducible search. Advance the window after reviewing the candidates. Check response totals and page limits before moving on. These example searches use [Commons](https://www.mediawiki.org/wiki/API:Etiquette) and the [WordPress Photo Directory](https://wordpress.org/photos/guidelines/). Use only the series relevant to this batch.

```sh
batch=december-print
python "$TOOLS/commons.py" --series posters --category '2026 posters' \
  --after 2026-12-01T00:00:00Z --before 2026-12-28T00:00:00Z --out "$batch-design.jsonl"
python "$TOOLS/directory.py" --series pattern --series technology \
  --after 2026-12-01T00:00:00 --before 2026-12-28T00:00:00 --out "$batch-photo.jsonl"
```

Check the records and sample the source pages before fetching. Keep the allowlist narrow. The collector skips known works, stops the affected host on access or rate limits and records failures privately. Check the reason before using `--retry`. Keep one collector per host and respect site terms. The output is an intake queue. No command here publishes a page.

```sh
python "$TOOLS/collect.py" "$batch-design.jsonl" "$batch-photo.jsonl" \
  --host upload.wikimedia.org --host pd.w.org --limit 300
python "$TOOLS/render.py" --jobs 2
python "$TOOLS/visual.py" embed --prior prior
python "$TOOLS/assess.py" score --plan "$TOOLS/studio.json" --out "$batch-scores.jsonl"
python "$TOOLS/assess.py" duplicates --scores "$batch-scores.jsonl" \
  --baseline baseline.json --threshold .94 --out "$batch-pairs.jsonl"
python "$TOOLS/sheets.py" --scores "$batch-scores.jsonl" --board 'poster' --out "$batch-sample.jpg"
```

A board can include visual descriptions in `subjects` and false matches in `avoid`. Each accepted work must clear `subject_min` for the strongest subject and `fit_min` for its lead over the strongest alternative, including general themes. Tune the cutoffs against a representative sheet. Rescore after editing the descriptions.

Review the contact sheets, including borderline matches and the least confident candidates. Use `--matches` for pairs, `--page` for more and `--board` to inspect specific groups. Examine the full image and original record if a thumbnail leaves any doubt. Visual scores are fallible. Reject duplicates, defects, incidental personal details, unsuitable subjects and mislabeled work. Check historic posters individually when the propaganda classifier flags ordinary graphic design. For confirmed false positives, put only the reviewed output SHA-256 values in `checked_posters` in the private plan. Text checks, other safety filters and strong flags still apply. Keep a private copy of the plan for local exclusions in `exclude`. For a handpicked shortlist, pass `--allow FILE` with a JSON array of full 24-character receipt IDs. The score and pair files are checked against a matching proof.

## Collect interface design

Use the [Uiverse collection](https://github.com/uiverse-io/galaxy/tree/adbd2adde0a299a3956ea288fb444ec01891ca41) for independently authored controls and patterns. The importer checks both the archive and the [licence](https://github.com/uiverse-io/galaxy/blob/adbd2adde0a299a3956ea288fb444ec01891ca41/LICENSE) against their expected hashes. It keeps the author, permanent file link, MIT notice and rendering changes with every still. It filters out scripts, remote dependencies and embedded images. Keep the browser isolated and the output separate from the site. Only still images reach the publishing path.

```sh
revision=adbd2adde0a299a3956ea288fb444ec01891ca41
mkdir -p galaxy/runtime
curl -fsSL "https://codeload.github.com/uiverse-io/galaxy/tar.gz/$revision" -o "galaxy/$revision.tgz"
python "$TOOLS/galaxy.py" prepare "galaxy/$revision.tgz" "galaxy/$batch.jsonl"
cp "$TOOLS/galaxy-stills.mjs" galaxy/runtime/
npm install --prefix galaxy/runtime --ignore-scripts --no-audit --no-fund --save-exact playwright-core@1.44.1 pngjs@7.0.0
mkdir "galaxy/$batch"
docker run --rm --init --network none --read-only --cap-drop ALL --security-opt no-new-privileges \
  --user "$(id -u):$(id -g)" --cpus 1.5 --memory 1g --pids-limit 160 --shm-size 192m \
  --tmpfs /tmp:rw,nosuid,nodev,size=350m -v "$PWD/galaxy/runtime:/renderer:ro" \
  -v "$PWD/galaxy/$batch.jsonl:/items.jsonl:ro" -v "$PWD/galaxy/$batch:/images" \
  mcr.microsoft.com/playwright:v1.44.1-jammy node /renderer/galaxy-stills.mjs /items.jsonl /images 300
python "$TOOLS/galaxy.py" ingest "galaxy/$revision.tgz" "galaxy/$batch"
```

Run the thumbnail, embedding and selection steps above on the resulting receipts. Review the complete batch for layout errors, boilerplate, brand assets, unlicensed illustrations and nearly identical variations. For the next pass use the remaining rows or raise the limit on the same input and output. A finished frame and its receipt are skipped on rerun.

## Approve an edition

For each subsequent batch add `--previous PREVIOUS.json` to `propose.py`, pointing at the last published selection. This preserves accepted IDs, board locations and publication dates. Keep the same archive, original baseline and private plan with its exclusions. Use that plan for both scoring and selection. If a previous entry was withdrawn, first retire its ID from a new copy of the previous selection and prune empty boards and publishers. Keep the old manifest as a receipt.

```sh
python "$TOOLS/propose.py" --plan "$TOOLS/studio.json" --scores "$batch-scores.jsonl" \
  --matches "$batch-pairs.jsonl" --baseline baseline.json --moderation moderation.json \
  --limit 300 --out "$batch.json"
python "$TOOLS/sheets.py" --selection "$batch.json" --out "$batch-selected.jpg"
python -m pip install opencv-python-headless==5.1.0.95
python "$TOOLS/align.py" "$batch.json" --out "$batch-crops.jsonl"
if [ -s "$batch-crops.jsonl" ]; then
  python "$TOOLS/sheets.py" --matches "$batch-crops.jsonl" --out "$batch-crops.jpg"
fi
```

Review every page of the matched pairs. The alignment pass compares local details on up to 32 visual neighbours per addition. It can catch a second scan, a crop, or a colour variant. Two different pieces can share a masthead, artist’s signature or studio backdrop. Decide each case by eye. Add rejected IDs to the private plan, then propose a new batch under a fresh name and recheck it. When refreshing a published edition, pass `--previous PREVIOUS.json` to `align.py` too. This compares additions with the catalogue while skipping previously reviewed pairs.

For a refresh, review the additions separately. Pass the last published selection to `sheets.py` to leave out earlier work. With `--matches` it still shows the old image alongside a new possible duplicate. The command prints the page count. Keep the same seed and dimensions while going through the pages. Each sheet has a matching JSON file of IDs in reading order. Zero additions produces no sheet.

```sh
python "$TOOLS/sheets.py" --selection "$batch.json" --previous PREVIOUS.json \
  --page 1 --out "$batch-new-1.jpg"
```

Once the shortlist is settled, build the public similarity index and review the edition.

```sh
python "$TOOLS/visual.py" related "$batch.json" --limit 128
node "$REPO/deploy/edition.mjs" review . --selection "$batch.json" --moderation moderation.json --json
```

The selection checks permissions, quality, exclusions and duplicates by source, input and output digests, difference hashes, whole-image light and dark structure and visual similarity. Inspect the counts by board, creator, era and licence. Review holds in `BATCH.decisions.jsonl` and verify the public destination. The neighbour index contains public image hashes. A changed selection, receipt, analysis, image, neighbour list or moderation log invalidates the review. Supply the reviewed digest explicitly.

```sh
node "$REPO/deploy/edition.mjs" stage . --selection "$batch.json" \
  --moderation moderation.json --approve "$REVIEWED_DIGEST" --out "stage-$batch" --json
```

Staging writes a new directory and builds the search index with the real CLI. Use a fresh destination on the same filesystem. `nodes/` holds the studio nodes and `registry/` holds only the studio records, edition manifest and neighbour lists. `edge/` holds validated public media. Never serve the archive, the registry directory or an unfiltered file tree. Keep ownership records, claim data, reports, decisions and non-studio nodes in place. Stop on a handle collision. Check the live decision log once more before cutover.

Load a separate replica with the two example publishers, the new studio files and the gateway. Verify the complete seeded feed for unique images, sources and visible credit, two different seeds, repeats of the same seed, style filters, nearest neighbours, a credited save and withdrawal. Check desktop, narrow screens, CLI, MCP and the native app. Exercise reports on the replica only. Use the [gateway](../deploy/server.mjs) and [media policy](../deploy/showcase.caddy) together. Switch the service and media roots together with a retained previous release. Verify the public readback. Roll back code and studio media together if the checks fail, preserving all live decisions and reports.

### Switch studio files

The activation tool targets the studio's production origins. Run it with the service user on a private filesystem. Take an independent backup first. If this is the original 4,039-image installation, use `node deploy/atlas-credits.mjs STAGED_DATA Pour-Discover.json NEW_DIRECTORY` with a copy of the public example boards and their two studio records. Merge only the resulting public board and registry files into the staged tree. This is a one-time credit update. Subsequent editions can omit the update.

```sh
node "$REPO/deploy/activate.mjs" inspect "stage-$batch" --json
```

Check the returned digest against the approved edition. Keep the returned `seal` separately. Transfer only `nodes` and `registry` from that stage into a fresh `DATA/.editions/DIGEST/incoming` directory on the host. Keep the edge assets separate. Restrict write access to the operator and use the same filesystem as the live data. Run the following from the same host with `DATA`, `REVIEWED_DIGEST` and `SEAL` set.

```sh
node "$REPO/deploy/activate.mjs" prepare "$DATA" --approve "$REVIEWED_DIGEST" --seal "$SEAL" --json
```

Preparation verifies the transferred bytes and builds a private receipt. It checks studio ownership, the credit update, board visibility, search entries and the current moderation log. Stop all writers, including the service, before the following step. Keep them stopped if an interruption leaves a journal and an incomplete switch.

```sh
node "$REPO/deploy/activate.mjs" publish "$DATA" --approve "$REVIEWED_DIGEST" --seal "$SEAL" --json
```

Start the matching gateway and switch the edge. For a failed or interrupted switch with a journal, stop writers again and run `restore` with the same arguments. Restore the matching service and edge revision. The journal names only the paths that moved. Reports, moderation, unrelated accounts and private data stay in place. A first rollback to software without moderation is refused while any withdrawal is active. Keep the current moderation-aware release in that case. Retain the previous release and receipts until public verification is complete.

## Withdraw or restore a work

A verified handle identifies the site that published a board. The work’s creator and licence travel separately. Anyone can open an indexed image and choose **Report**. The registry checks the image identity and stores the notice privately. A report alone does not remove an image.

Review notices locally on the registry host, with `POUR_HOME` set to its private registry root. Treat output as confidential. Confirm the work, original record, requested change and authority of the claimant. Use the case ID and check the preview before recording a decision.

```sh
pour registry reports --json
pour registry decide "$ID" --action hide --dry-run --json
pour registry decide "$ID" --action hide --yes --json
```

`hide` suppresses the published file hash and normalized source key across the index, participating studio boards and media checks. The key ignores a leading `www.`, the default port, fragments, a trailing slash and common campaign parameters. It sorts the remaining query fields so their order does not affect the match. Recheck item search, public profile, board manifest, thumbnail, preview, original, aliases and related results. Add confirmed alternate works or derivatives to the intake exclusions. Keep the decision log on every subsequent deployment. Re-encoded copies at a new source can need human review. Other publishers control their own servers. Previously downloaded private copies stay under their owners’ control.

Use `dismiss` for an unsupported pending report. For a corrected credit, update the studio receipt and selection, review the revised publication and verify the correction. Use `restore` only after resolving a prior hide. Preview and apply with the same flags. Other active hides still apply. Keep a private record of the evidence and check public delivery after any change.
