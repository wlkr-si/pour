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
| `board.items[]` | `id`, `kind`, `title`, `hash`, `mime`, `width`, `height`, `source_url`, `tags`, `palette`, optional `section`, `note`, `caption`, `author`, and a nullable `styleguide` |
| `board.flows[]` | `id`, `slug`, `title`, `app_name`, `tags`, and ordered `steps` with `item_id`, `screen_name`, `caption`, and `interaction` |
| `tokens.palette[]` | Up to eight ranked board swatches with `hex` (sRGB `#rrggbb`), OkLab `l`, `a`, `b`, and normalized `weight` |
| `tokens.styles` | Merged style-guide string arrays for `colors`, `fonts`, `type_scale`, `radii`, `spacing`, and optional `shadows` |

Pour uses the vendored [anomalyco/psychoscript](../vendor/psychoscript/README.md) interpreter in pure plan mode. The wrapper parses the `boardJson` and `tokensJson` inputs, calls your function, and serializes the return value. Recipes have no filesystem, network, clock, randomness, or host functions. Pour handles reading the script and writing any requested output outside the interpreter.

Use the interpreter's JavaScript subset. `node --check SCRIPT.js` checks syntax, then `pour recipe BOARD SCRIPT.js --dry-run --json` checks the recipe in the real runtime. Pour caps script files at 64 KiB and board JSON at 8 MB. Each run is bounded by 1.5 seconds, 4 million steps, a 64 MB heap, and a 2 MB result.

## Shipped recipes

Pour ships 23 confined recipes. The examples use the Atelier and Mono demo boards. Run `tools/demo-network --seed-only` and set `POUR_HOME` to the printed Atelier library for `editorial-objects` or the Mono library for `mono-design-system` and `mobile-onboarding-flow`. For the moodboard example, set `library="$POUR_HOME"` first.

| Recipe | Output | Example |
| --- | --- | --- |
| `css.js` | CSS custom properties | `pour recipe editorial-objects recipes/css.js --out palette.css` |
| `tailwind.js` | Tailwind v4 `@theme` declarations | `pour recipe mono-design-system recipes/tailwind.js --out theme.css` |
| `rune.js` | Rune palette function | `pour recipe mono-design-system recipes/rune.js --out palette.rs` |
| `swiftui.js` | SwiftUI color palette | `pour recipe mono-design-system recipes/swiftui.js --out PourPalette.swift` |
| `ios-uikit.js` | SwiftUI `PourPalette` with automatic UIKit and AppKit appearance colors and numbered swatches | `pour recipe mono-design-system recipes/ios-uikit.js --out PourDynamicPalette.swift` |
| `screens.js` | JSON list of saves used in flows | `pour recipe mobile-onboarding-flow recipes/screens.js --out screens.json` |
| `figma-tokens.js` | Tokens Studio legacy single-file JSON with a `board` set for colors, typography, radii, and spacing | `pour recipe mono-design-system recipes/figma-tokens.js --out tokens.json` |
| `flutter.js` | Material 3 `PourTheme` with swatch constants, `colorScheme()`, and `themeData()` | `pour recipe mono-design-system recipes/flutter.js --out pour_theme.dart` |
| `android-compose.js` | Kotlin Material 3 color schemes with AA ink pairing and numbered swatches | `pour recipe mono-design-system recipes/android-compose.js --out Color.kt` |
| `markdown.js` | Moodboard with sections, image saves, and attributed quotes | `pour recipe editorial-objects recipes/markdown.js --out "$library/moodboard.md"` |
| `changelog-md.js` | PR-ready design changelog with palette contrast, typography, grouped references, attributed quotes, and ordered flows | `pour recipe mobile-onboarding-flow recipes/changelog-md.js --out design-changelog.md` |
| `contrast-audit.js` | JSON with every unique pair of palette swatches and its contrast rating | `pour recipe editorial-objects recipes/contrast-audit.js --out contrast.json` |
| `flow-audit.js` | Markdown review with the app name and ordered steps for each multi-screen flow | `pour recipe mobile-onboarding-flow recipes/flow-audit.js --out flow-review.md` |
| `svg-palette.js` | Standalone 800 px SVG with the board title, color swatches, and text contrast ratings | `pour recipe editorial-objects recipes/svg-palette.js --out palette.svg` |
| `design-brief.js` | Markdown creative brief with palette contrast, typography and style-guide specimens, UI flows, annotated references, and attributed quotes | `pour recipe mobile-onboarding-flow recipes/design-brief.js --out design-brief.md` |
| `css-theme.js` | Light and dark CSS custom properties with a board accent, contrasting accent ink, and numbered palette swatches | `pour recipe mono-design-system recipes/css-theme.js --out board-theme.css` |
| `taste-report.js` | Markdown report on item kinds, flows, sections, tags, source hostnames, orientations, and palette balance | `pour recipe editorial-objects recipes/taste-report.js --out taste-report.md` |
| `accessibility-report.js` | Markdown report with WCAG text contrast, near-duplicate swatch pairs, and color vision deficiency collisions | `pour recipe editorial-objects recipes/accessibility-report.js --out accessibility.md` |
| `svg-contrast-grid.js` | Standalone vector matrix of WCAG text contrast for the palette, Paper, and Obsidian | `pour recipe editorial-objects recipes/svg-contrast-grid.js --out contrast-grid.svg` |
| `react-tokens.js` | Dependency-free TypeScript palette, light and dark themes, and typography tokens | `pour recipe mono-design-system recipes/react-tokens.js --out board-tokens.ts` |
| `shadcn-theme.js` | Tailwind v4 inline theme with light and dark shadcn/ui colors, AA text pairs, and radius utilities | `pour recipe mono-design-system recipes/shadcn-theme.js --out shadcn.css` |
| `figma-variables.js` | Figma-style Light and Dark variable collection with RGBA colors and numeric spacing and radii | `pour recipe mono-design-system recipes/figma-variables.js --out variables.json` |
| `brand-kit-md.js` | Brand handoff with board direction, graded color roles, style samples, caption highlights, and Mobbin flows | `pour recipe mobile-onboarding-flow recipes/brand-kit-md.js --out BRAND.md` |

The three exports share a palette. The two most chromatic swatches supply primary and accent. With one swatch the accent is a contrasting blend. The lightest and darkest swatches supply the surfaces, tinted toward white or black when needed. Empty boards start with olive, paper, and obsidian.

Place the contents of `shadcn.css` after your Tailwind v4 import in place of the existing theme definitions. Put `.dark` on the root element for dark mode. Each foreground meets 4.5:1 against its matching fill, using black or white when the preferred ink falls short.

Use `variables.json` with tooling that reads a named collection and `valuesByMode` keyed by mode name. Color descriptions include hex values and contrast against suggested text. Single numeric spacing and radius samples become pixels in both modes, with 16 pixels per rem. Compound lengths stay in the handoff. For the Tokens Studio legacy importer, use `figma-tokens.js`.

`BRAND.md` pairs each fill with black or white text and grades the unrounded contrast ratio. It includes the first three captioned saves in board order and summarizes each flow as an ordered screen sequence.

Use the legacy `value`/`type` format in Tokens Studio. The typography group contains independent family and size tokens, plus line-height and weight tokens when the captured scale supplies them. Flutter uses the first swatch as the seed and the first captured font family when available. On boards without swatches it uses the first six-digit guide color or Material blue. [Tokens Studio token formats](https://docs.tokens.studio/manage-settings/token-format)

The contrast audit rates the unrounded ratio against WCAG 2.1 text thresholds. `AAA` is at least 7:1, `AA` is at least 4.5:1, and `AA Large` is at least 3:1. Lower values are `Fail`. `contrast` is the rounded display value. [WCAG 2.1 minimum contrast](https://www.w3.org/WAI/WCAG21/Understanding/contrast-minimum), [WCAG 2.1 enhanced contrast](https://www.w3.org/WAI/WCAG21/Understanding/contrast-enhanced)

The SVG palette and CSS theme compare Paper `#F5F4F1` and Obsidian `#181817` as text inks. The SVG labels a swatch `Below AA` when both inks fall short of 4.5:1 and puts that label on a contrasting backing. The CSS theme uses the highest-chroma swatch that meets AA with either ink and falls back to Pour's olive if none qualifies. Numbered swatches are shared by both themes.

The design brief includes rationale saved with `pour annotate BOARD ITEM_ID "Caption"`. The taste report counts named sections and shows unsectioned saves in their own row. It ranks tags and hostnames by item count and uses swatch weights for the light and dark split, with an OkLab lightness of 0.5 as the cutoff.

The accessibility report rates each ranked swatch against Paper and Obsidian and labels ratios below 3:1 `Low`. It compares distinct colors from the underlying saves for near-duplicates with an OkLab distance below 0.04, showing up to 100 pairs. Full-severity Machado simulations flag ranked palette pairs that go from at least 0.08 OkLab distance to below 0.05 under protanopia, deuteranopia, or tritanopia.

The contrast grid reserves two of its eight slots for Paper and Obsidian and fills the other slots with the highest-ranked distinct board colors. Read the foreground across the top and the background down the left. Cell labels show ratios to two decimal places, and the SVG cell titles preserve the unrounded values used for grading. `AA+` means AA for large text and `—` marks ratios below 3:1.

Import `palette`, `theme`, and `typography` directly from the generated TypeScript module. `palette` contains ranked `swatches` and captured `guide` colors. `theme.light` and `theme.dark` share an accent with AA ink, using a qualifying board swatch, a guide color, or Pour olive in that order. `typography` carries captured font families and type-scale entries, including size, line height, weight, and family where available.

Use `PourPalette.surface`, `surfaceRaised`, `ink`, `inkSoft`, `accent`, `accentInk`, and `border` in SwiftUI on iOS 15+ and macOS 12+. These roles resolve for the current appearance. The numbered `swatch1` onward preserve the original ranked colors in both appearances. The `swiftui.js` exporter also defines `PourPalette`, so choose one of the two Swift exports per module.

Use `PourLightColors` or `PourDarkColors` from `pour.theme` as the `colorScheme` in Compose `MaterialTheme`. The schemes derive accents from the board, adjust their tones for each appearance, and pair them with text inks that meet 4.5:1. `PourSwatch1` onward expose the original ranked colors. [Material 3 color roles](https://developer.android.com/reference/kotlin/androidx/compose/material3/ColorScheme)

Paste the generated changelog into a pull request description. It includes each save's rationale when present, captured typography, attributed quotes, and flow steps in board order. Sections appear when the board has content for them.

### Reimport a Markdown moodboard

Write the Markdown file at the library root so its relative `blobs/` and `thumbs/` paths resolve. To share it, copy the referenced files beside the Markdown with those paths intact. Image saves use their originals and other saves use their image previews.

```sh
library="${POUR_HOME:-$HOME/.pour}"
pour recipe editorial-objects recipes/markdown.js --out "$library/moodboard.md"
pour import --from markdown "$library/moodboard.md" --board roundtrip --dry-run --json
```

The import carries over image titles, sections, quote text, and bylines. Use a Pour bundle for flow metadata, tags, style-guide records, and original non-image media.
