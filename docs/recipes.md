# Pour recipes

Run recipes from the Pour checkout, where the shipped examples live in `recipes/`.

```sh
pour recipe BOARD SCRIPT.js [--out FILE] [--replace] [--dry-run] [--json]
pour recipe mono-design-system recipes/figma-tokens.js --out tokens.json --json
```

Without `--out`, read the recipe's return value from the response's `result` field. With `--out`, Pour writes strings as text and serializes other values as JSON. Use `--dry-run` to see the result without writing. Use `--replace` to overwrite a file with different contents.

## Author a recipe

Define `recipe(board, tokens)` in a UTF-8 `.js` file and return a string or a JSON-serializable value.

```js
function recipe(board, tokens) {
  return { title: board.title, colors: tokens.palette.map(swatch => swatch.hex) }
}
```

| Input | Fields |
| --- | --- |
| `board` | `slug`, `title`, `description`, `visibility`, `tags`, `items`, `flows` |
| `board.items[]` | `id`, `kind`, `title`, `hash`, `mime`, `source_url`, `tags`, `palette`, optional `section`, `note`, `author`, and a nullable `styleguide` |
| `board.flows[]` | `id`, `slug`, `title`, `app_name`, `tags`, and ordered `steps` with `item_id`, `screen_name`, `caption`, and `interaction` |
| `tokens.palette[]` | Up to eight ranked board swatches with `hex` (sRGB `#rrggbb`), OkLab `l`, `a`, `b`, and normalized `weight` |
| `tokens.styles` | Merged style-guide string arrays for `colors`, `fonts`, `type_scale`, `radii`, `spacing`, and optional `shadows` |

Pour uses the vendored [anomalyco/psychoscript](../vendor/psychoscript/README.md) interpreter in pure plan mode. The wrapper parses the `boardJson` and `tokensJson` inputs, calls your function, and serializes the return value. Recipes have no filesystem, network, clock, randomness, or host functions. Pour handles reading the script and writing any requested output outside the interpreter.

Use the interpreter's JavaScript subset. `node --check SCRIPT.js` checks syntax, then `pour recipe BOARD SCRIPT.js --dry-run --json` checks the recipe in the real runtime. Pour caps script files at 64 KiB and board JSON at 8 MB. Each run is bounded by 1.5 seconds, 4 million steps, a 64 MB heap, and a 2 MB result.

## Shipped recipes

The examples use the Atelier and Mono demo boards.

| Recipe | Output | Example |
| --- | --- | --- |
| `css.js` | CSS custom properties | `pour recipe editorial-objects recipes/css.js --out palette.css` |
| `tailwind.js` | Tailwind v4 `@theme` declarations | `pour recipe mono-design-system recipes/tailwind.js --out theme.css` |
| `rune.js` | Rune palette function | `pour recipe mono-design-system recipes/rune.js --out palette.rs` |
| `swiftui.js` | SwiftUI color palette | `pour recipe mono-design-system recipes/swiftui.js --out PourPalette.swift` |
| `screens.js` | JSON list of saves used in flows | `pour recipe mobile-onboarding-flow recipes/screens.js --out screens.json` |
| `figma-tokens.js` | Tokens Studio legacy single-file JSON with a `board` set for colors, typography, radii, and spacing | `pour recipe mono-design-system recipes/figma-tokens.js --out tokens.json` |
| `flutter.js` | Material 3 `PourTheme` with swatch constants, `colorScheme()`, and `themeData()` | `pour recipe mono-design-system recipes/flutter.js --out pour_theme.dart` |
| `markdown.js` | Moodboard with sections, image saves, and attributed quotes | `pour recipe editorial-objects recipes/markdown.js --out "$library/moodboard.md"` |
| `contrast-audit.js` | JSON with every unique pair of palette swatches and its contrast rating | `pour recipe editorial-objects recipes/contrast-audit.js --out contrast.json` |
| `flow-audit.js` | Markdown review with the app name and ordered steps for each multi-screen flow | `pour recipe mobile-onboarding-flow recipes/flow-audit.js --out flow-review.md` |

Use the legacy `value`/`type` format in Tokens Studio. The typography group contains independent family and size tokens, plus line-height and weight tokens when the captured scale supplies them. Flutter uses the first swatch as the seed and the first captured font family when available. On boards without swatches it uses the first six-digit guide color or Material blue. [Tokens Studio token formats](https://docs.tokens.studio/manage-settings/token-format)

The contrast audit rates the unrounded ratio against WCAG 2.1 text thresholds. `AAA` is at least 7:1, `AA` is at least 4.5:1, and `AA Large` is at least 3:1. Lower values are `Fail`. `contrast` is the rounded display value. [WCAG 2.1 minimum contrast](https://www.w3.org/WAI/WCAG21/Understanding/contrast-minimum), [WCAG 2.1 enhanced contrast](https://www.w3.org/WAI/WCAG21/Understanding/contrast-enhanced)

### Reimport a Markdown moodboard

Write the Markdown file at the library root so its relative `blobs/` and `thumbs/` paths resolve. To share it, copy the referenced files beside the Markdown with those paths intact. Image saves use their originals and other saves use their image previews.

```sh
library="${POUR_HOME:-$HOME/.pour}"
pour recipe editorial-objects recipes/markdown.js --out "$library/moodboard.md"
pour import --from markdown "$library/moodboard.md" --board roundtrip --dry-run --json
```

The import carries over image titles, sections, quote text, and bylines. Use a Pour bundle for flow metadata, tags, style-guide records, and original non-image media.
