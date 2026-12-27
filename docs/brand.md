# Pour brand and interface

Build from this file and [tokens.json](../brand/tokens.json). Names in `code` are token paths. Sizes are px and times are ms unless a line says otherwise. The product itself is described in [spec.md](spec.md). If the two disagree about how something looks, this file wins.

## Idea

A quiet room for your pictures. The pictures are the colour. Everything Pour draws is paper, ink and space.

- One subject on the first screen.
- Short plain words. One dry joke is welcome. Two is a crowd.
- When a layout is unclear, fix the layout. Do not add a line that explains it.
- Paper (light) and Obsidian (dark) are equal. Follow the system setting. There is no theme switch in the header.

## Name and address

- The product is **Pour**, with a capital, in every sentence.
- The address is `pour.sh`, always lowercase, even at the start of a sentence.
- A person is `pour.sh/@handle`, or `@handle` where Pour is already obvious.
- A handle is 3 to 24 lowercase letters, digits, hyphens or underscores. It cannot start or end with a hyphen. Turn capitals into lowercase as they are typed.
- Install: `curl -fsSL https://pour.sh/install | sh`. Set it in mono, on one line, with a Copy button.
- Set the name and the address in Geist 500 with tracking at -0.04em (`brand.addressTrackingEm`). Drawn versions are in [wordmark](../brand/wordmark).

| Written as | Use it for |
| --- | --- |
| `Pour` | the header, the footer, any sentence |
| `pour.sh`, all ink | the site, stickers, the end of a video |
| `pour.sh/@ines` on one line, `pour.sh/@` in `text.secondary` and the name in ink | profiles, cards, links |
| `pour.sh/` over `@ines`, line height 0.92, same two tones | square and narrow places only |

The two-tone versions stop at 14px. Below that, use one ink.

## Icon and mark

The mark is **Monolith P**: an arched column with a square leaning on its shoulder. Two flat pieces. It is a letter, a standing stone and a picture hung on a wall, in that order.

| File in [icon](../brand/icon) | Use it for |
| --- | --- |
| `pour-icon.svg` | the app icon on the web, in sidebars, stores and the clipper. PNGs at 16, 32, 48, 64, 128, 180, 256, 512 and 1024 are in `png` |
| `pour-icon-macos.svg`, `pour.icns` | the Dock and `Pour.app`. The tile is 824 inside 1024, as macOS expects |
| `pour-mark-light.svg` | the bare mark on a light ground |
| `pour-mark-dark.svg` | the bare mark on a dark ground |
| `favicon.svg` | browser tabs. The square turns to paper when the browser is dark |
| `pour-menubar.svg` | the macOS menu bar, as a template image. The two pieces stand 1 apart because there is only one colour |

| Piece | App icon | Bare, light | Bare, dark |
| --- | --- | --- | --- |
| Ground | `brand.olive` `#98904A` | none | none |
| Column | `brand.paper` `#F7F6F3` | olive | olive |
| Square | `brand.obsidian` `#0B0B0C` | obsidian | paper |

- **Construction, on a 64 tile.** The tile has corner 12. The column is 16 wide, from x 12 to 28, starts at y 8 and stands on the bottom edge. Its top left shoulder is a quarter circle of radius 16. The square is 24 wide and 32 high, from x 28 to 52 and y 8 to 40. Every straight edge is a multiple of 4, so it is exact at 16, 32, 48 and 64.
- The bare mark is the same drawing without the tile, 40 x 56.
- Smallest: the app icon and favicon at 16, the bare mark at 14 high.
- Clear space is one column width on every side: a quarter of the app icon, two sevenths of the bare mark's height.
- Beside the name, use the bare mark at 1.25 times the capital height, standing on the baseline, with a gap of half the capital height. At 16px type that is 14 high and a gap of 6.
- One mark on a screen. In the app and web header it stands beside the name or the name stands alone. It never sits on or next to a person's pictures.
- Never slant, outline, round, shade, animate or recolour it. Never put it in a black box. Never add glass, gloss, a gradient or a shadow.

## Colour

| Token | Paper | Obsidian | For |
| --- | --- | --- | --- |
| `surface.page` | `#F7F6F3` | `#0B0B0C` | every page and the header |
| `surface.raised` | `#FDFCFA` | `#141415` | inspector, menus, dialogs, notices |
| `surface.sunken` | `#EFEDE8` | `#060607` | pinboard ground |
| `line.hairline` | `#E3E0D9` | `#232325` | between two surfaces |
| `line.strong` | `#C9C5BB` | `#3D3D40` | edge of a menu, dialog or notice |
| `text.primary` | `#161513` | `#EDECE8` | ink |
| `text.secondary` | `#625F58` | `#9C9A95` | quiet words, placeholders, field rule |
| `text.tertiary` | `#8C8880` | `#66655F` | disabled controls only |
| `control.hover` | `#ECEAE4` | `#1A1A1C` | quiet button under the pointer, picture still loading |
| `control.pressed` | `#E1DED6` | `#252527` | quiet button pressed, menu item under the pointer |
| `action.rest` | `#161513` | `#EDECE8` | the filled button |
| `action.hover` | `#33312D` | `#D3D1CB` |  |
| `action.pressed` | `#4A4741` | `#B8B6AF` |  |
| `action.text` | `#F7F6F3` | `#0B0B0C` | words on the filled button |
| `selection.fill` | `#DAD5C8` | `#333336` | selected text |
| `selection.text` | `#161513` | `#EDECE8` |  |
| `overPicture.edge` | `#1615131A` | `#FFFFFF1F` | 1px edge on every picture |
| `overPicture.scrim` | `#16151366` | `#000000A6` | behind a dialog |
| `focus` | `#161513` | `#EDECE8` | focus ring |
| `danger` | `#A32A1E` | `#F08A7C` | a broken rule, Delete |
| `success` | `#2B6843` | `#86C29C` | free, verified |

- **Ink is the accent.** The brand colours live in the icon and the mark, never in the interface.
- One filled button on a screen at most.
- Only `overPicture` has alpha, because only it sits over pictures.
- Danger and success always come with words.
- Tertiary fails AA. Never use it for a word someone needs.
- Hairlines are too faint to identify a control. A field is identified by a secondary or ink rule.
- **Never dim, tint, invert or round off a saved picture.** A white screen stays white on Obsidian, because people read colours from it.

### Contrast

WCAG ratio. Text needs 4.5.

| Theme | Ink on | page | raised | sunken | hover | pressed |
| --- | --- | --- | --- | --- | --- | --- |
| Paper | text.primary and focus | 16.89 | 17.80 | 15.60 | 15.17 | 13.57 |
| Paper | text.secondary | 5.89 | 6.21 | 5.44 | 5.29 | 4.74 |
| Paper | text.tertiary | 3.27 | 3.44 | 3.02 | 2.93 | 2.63 |
| Paper | danger | 6.68 | 7.04 | 6.17 | 6.00 | 5.37 |
| Paper | success | 6.14 | 6.47 | 5.67 | 5.52 | 4.94 |
| Obsidian | text.primary and focus | 16.64 | 15.57 | 17.13 | 14.70 | 12.94 |
| Obsidian | text.secondary | 7.00 | 6.55 | 7.20 | 6.18 | 5.44 |
| Obsidian | text.tertiary | 3.36 | 3.15 | 3.46 | 2.97 | 2.62 |
| Obsidian | danger | 8.09 | 7.57 | 8.32 | 7.14 | 6.29 |
| Obsidian | success | 9.57 | 8.95 | 9.85 | 8.45 | 7.44 |

Words on the filled button at rest, hover and pressed: Paper 16.89, 12.01, 8.56. Obsidian 16.64, 12.88, 9.69. Selected text: Paper 12.45, Obsidian 10.65. Everything selected turns to ink.

## Type

Geist at 400 and 500, Geist Mono at 400. Files are in [fonts](../brand/fonts). No 600, no italics, no capitals for style.

| `shared.type` | Size and line | Weight | Tracking | For |
| --- | --- | --- | --- | --- |
| `display` | 64/68 | 500 | -2.56 | the claim, in windows 1200 and wider |
| `displaySmall` | 44/48 | 500 | -1.76 | the claim, below 1200 |
| `title` | 28/32 | 500 | -0.7 | board name |
| `heading` | 16/24 | 500 | -0.16 | Pour in the header, section names, dialog question |
| `body` | 14/20 | 400 | 0 | words |
| `label` | 14/20 | 500 | 0 | buttons and header links |
| `caption` | 12/16 | 400 | 0 | picture captions, zoom level |
| `code` | 12/16 mono | 400 | 0 | hex codes, commands, file paths |
| `footer` | 12/18 | 400 | 0 | footer line |

Mono is only for things you copy into a machine: hex codes, commands and file paths. Handles, dates and picture sizes are Geist.

## Space and shape

- Space: 4, 8, 12, 16, 24, 32, 48, 64, 96, 128.
- Corners: pictures 0, controls 6, menus, dialogs and notices 10, dots and faces round. A screenshot keeps the corners it was saved with.
- Hairlines are 1, between two surfaces or around something that floats. Never between rows. Space does that.
- No shadows and no blur.
- Buttons are 36 high with 14 at each side. They are 44 high below 600 and wherever the pointer is a finger. Header links follow the same rule.

## Header

- 64 high, 56 below 600, in `surface.page`, fixed to the top. A hairline appears under it only once the page has scrolled.
- In the app: Pour, then Wall, Pinboard, Flows and Discover. Search and New board sit at the right. The current view is ink and the rest are secondary.
- Pour is followed by 32, and links are 24 apart. Below 900 both are 16. Search and New board stay 24 apart.
- Below 600, Pinboard and New board leave.
- On a public page: Pour at the left, Search and Follow at the right.

## Wall

| Window from | Columns | Gutter | Margin |
| --- | --- | --- | --- |
| 0 | 2 | 12 | 16 |
| 600 | 3 | 20 | 24 |
| 900 | 3 | 32 | 32 |
| 1200 | 4 | 48 | 48 |
| 1680 | 5 | 48 | 64 |

- Column width is (window - 2 x margin - (columns - 1) x gutter) / columns. The row gap equals the gutter. The first picture starts 32 below the header.
- **Pictures are alone at rest.** From 900 up, hover or keyboard focus shows one caption 8 below the picture: its name at the left, five 8px palette dots 4 apart at the right. On someone else's picture, Repour takes the place of the dots. Nothing covers a picture and nothing moves.
- Below 900, or with a finger, there is no caption. The inspector has the name and the actions.
- Each picture has a 1px `overPicture.edge` drawn inside its bounds.
- Crop pictures taller than 2:1 to 2:1. The inspector shows all of it.
- While a picture loads, hold its exact shape in `control.hover`. If it never arrives, write its name there in `caption`, secondary, 12 from the lower left corner.

**Placement.** Take pictures in saved order. For each column keep y, the sum of height divided by width, and r, the number of pictures. Put the next picture in the column with the smallest y + 0.1r. Move right only when that column is smaller by more than 0.02. Then left is column x (width + gutter) and top is y x width + r x gutter. Tab order is saved order.

A server can do this with no script: work it out once for each column count, write column, y and r on each picture as custom properties, and let the media queries pick.

## Hover, focus and motion

- Hover changes a text colour or a flat fill. Press goes one step further from the page colour. Nothing scales, lifts, tilts or zooms.
- A link inside text or in the inspector gets a 1px underline, 3 below, on hover.
- Focus is a 2px `focus` ring, 3 away. A selected picture wears the same ring.
- A field has a 1px secondary rule beneath it. Focus makes it 2px ink. A broken rule makes it 2px danger. A field has no box and no ring.
- Keys: arrows move between pictures, Enter opens, Escape closes the top layer and returns focus to where it was, `/` opens search.

| `shared.motion` | ms | For |
| --- | --- | --- |
| `fast` | 120 | colour, captions, menus, dialogs, and anything leaving |
| `panel` | 200 | the inspector sliding in |
| `travel` | 320 | a jump along a flow |
| `reduced` | 80 | every fade when reduced motion is on, with no travel |

All use `cubic-bezier(0.2, 0, 0, 1)`. A picture fades in once when it loads. The wall never animates its layout.

## Flow strip

- Order: flow name and app name on one line, jump bar, screens, notes.
- The strip starts at the page margin and runs off the window.
- **Half a screen always shows at the window edge.** That is how it says there is more. No arrow, fade or scrollbar.
- Screen width is (window - margin - n x gap) / (n + 0.5). Height follows from the first screen's own shape. Every other screen takes that height and keeps its own shape. This needs no script and does not depend on window height.

| Window from | n, tall screens | n, wide screens | Gap |
| --- | --- | --- | --- |
| 0 | 1 | 1 | 12 |
| 600 | 2 | 1 | 24 |
| 900 | 4 | 1 | 24 |
| 1200 | 5 | 1 | 24 |
| 1680 | 6 | 1 | 24 |

- Show the jump bar from 4 screens up: number and name, 24 apart. Names of whole screens in view are ink and the rest are secondary. Without a script all are secondary and still work as links.
- The note sits 12 below its screen: the number in secondary, then the note. With no note, use the screen's name.
- To compare two flows, stack the strips 96 apart. They scroll separately.

## Palette bar

- Five equal square swatches, touching, each with the picture edge. Weight stays in the data and is not drawn.
- On a board: 32 high and one column wide. Below 900 it fills the row. Hover shows the hex.
- In the inspector: 40 high, with each code 8 below in `code`, lowercase and without the #.
- Press copies the code with the #. The code reads "Copied" for 1000 ms.

## Inspector

- It hangs below the header, so Search and New board stay in reach. It covers exactly the last column and never cuts a picture.
- Width is one column plus a fixed amount. This is 312 at 1200, 372 at 1440, 408 at 1920.

| Window from | Width |
| --- | --- |
| 0 | it is a page of its own |
| 900 | one column + 48 |
| 1200 | one column + 72 |
| 1680 | one column + 88 |

- `surface.raised`, a hairline on the top and the left, 24 padding, scrolls by itself. The wall behind it does not dim or move.
- A row 48 high holds Close, at the right. Then picture, name, maker, palette, From, Board, Tags and Size. Leave out a row that has nothing in it.
- At the foot: Find similar, Copy and Move. On someone else's picture, Repour comes first and is the filled button.
- Arrows change the picture while it is open.
- Without a script a picture links to its full file.

## Pinboard

- Plain `surface.sunken`. No dots, grid, texture or shadow.
- The zoom level is the only thing on it: `caption`, secondary, 24 from the bottom, on the page margin at the right.
- Alignment lines are 1px ink and show only while dragging.
- The ring sits on a 3px band of ground colour, so it survives overlaps.

## Search

- Search swaps the four views for one field, 480 wide, in 16/24 at weight 400. Close takes the place of Search and New board. On a phone the field takes the whole row.
- The placeholder is "A word, a tag or a colour". A hex code searches by colour.
- Results are the wall, changing as you type. No filter chips, no result count.
- Escape clears the field. Escape again closes it.
- Without a script it is a form that sends `q`. A static export without a script leaves Search out.

## Menus

- `surface.raised`, 1px `line.strong`, corner 10, padding 4, at least 180 wide, 4 from what opened it.
- Items are 36 high (44 for a finger) with 10 at each side, in `body`. No icons. The item under the pointer takes `control.pressed` and corner 6. From the keyboard it also gets the focus ring, drawn inside.
- Delete comes last, in danger.

## Dialogs and notices

- Deleting asks nothing. The picture goes to the trash and a notice says so: "Home of the Heron is in the trash. Undo". It stays 8000 ms, and longer while it has the pointer or focus.
- A notice is 44 high with 16 at each side, 24 from the bottom, centred, in the same surface, edge and corner as a menu. One at a time.
- Use a dialog only when something cannot be undone. It is 400 wide with 24 padding over `overPicture.scrim`.
- A dialog is a question, at most one line, and two buttons at the right. Buttons say what they do: "Keep them" and "Delete 12 pictures". Focus starts on the safe one.

## Empty states

One line in `heading` and one quiet button, where the first picture would be. No drawing and no icon.

| Place | Line | Button |
| --- | --- | --- |
| Wall or board | Drop a picture anywhere. | Choose files |
| Flows | No flows yet. | New flow |
| Following | Nobody yet. | Discover |
| Search | No zeppelin yet. | Clear |

Search repeats the word that was typed. For a colour it says "Nothing in that colour yet."

## Landing page

- **A picture and its wall label.** The picture is van Gogh's *The Bedroom*, 1889, from the Art Institute of Chicago (CC0): a room with his own pictures up. The label beside it is the claim, and they share a bottom edge.
- From 900 up: two equal columns with the wall's gutter, centred in the first screen. Below 900: picture, 40, claim. The caption "The Bedroom, 1889. Vincent hung his own pictures too." shows from 900 up.
- The header is Pour, then Discover and Sign in.
- **The sentence is the form:** "Claim", then the field `pour.sh/@you`, then "before it's gone". The prefix and the placeholder are secondary. What you type is ink.
- The address takes the largest size that fits the field, starting at the display size: 64, 48, 44, 32, 24, 20, 16. Measure it. Do not count letters, because letters differ in width. If 16 does not fit, the field scrolls. The row height never changes, so nothing jumps.
- One 20px line beneath holds every message. The button is "Claim it", 44 high with 20 at each side in `heading`, full width below 900.

| State | Rule | Third line | Message |
| --- | --- | --- | --- |
| Empty | 1px secondary | before it's gone | Free, and your pictures stay with you. |
| Under 3 characters | 2px ink | before it's gone | At least 3 characters. |
| Checking | 2px ink | before it's gone | Looking |
| Free | 2px ink | before it's gone | Nobody has it. It suits you. (success) |
| Taken or reserved | 2px ink | too late | Taken. vincent-g is free. |
| Wrong character | 2px danger | before it's gone | No spaces. van-gogh works. (danger) |
| No answer | 2px ink | before it's gone | Cannot check right now. |

- Check 220 ms after the last key. Show "Looking" only if the answer takes longer than 150 ms.
- A suggestion is a button that fills the field. Offer one only after checking that it is free.
- "Claim it" can always be pressed. When it cannot claim, it returns focus to the field.
- Without a script the form is sent, and the same page comes back with the message in place.
- Below the fold: the profile card at the left. At the right, on its bottom edge, "One address for everything you like." and the install line. Then the footer.

## Profile card

1200 x 630 with a 56 margin, on `surface.page`. One row of the person's pictures, 372 high, 24 apart, uncropped, running off the right edge. The address sits beneath at the largest of 64, 48 or 32 that fits. No logo: the address is the signature. On a page the card gets a hairline around it.

## Footer

"Pour" in `heading`, then "©2026 WLKR.SI · GitHub · X" in `footer`, secondary. Centred, 128 above, 48 below, 8 between. Links go to https://wlkr.si, https://github.com/wlkr-si/pour and https://x.com/wlkrsi. It is always below the fold: the page above it is at least as high as the window. The desktop app has no footer.

## What never appears

Ticket notches. Dashed or perforated dividers. Glass, blur, gloss, gradients or shadows. Helper text. Pills. Badges and counters. Icons beside words. Words over pictures. Brand colour in the interface. A second filled button. Confetti.

## Using the tokens

[tokens.json](../brand/tokens.json) holds `light` and `dark` with the same keys, then `shared`, `brand`, `icons`, `wordmark`, `fonts` and `address`. File paths start from the brand folder. Colours are `#RRGGBB`, or `#RRGGBBAA` inside `overPicture`.

Units: px, except `shared.motion` in ms and `brand.addressTrackingEm` in em. These have no unit: weights, counts of columns, screens, swatches and characters, `peek`, `maxPictureRatio` and `ease`.

**Rune.** Read the file at compile time, pick `light` or `dark` from `system_dark()`, and pass colours to `rune::hex`. Tracking is already px, as `TextStyle` expects. Load the three files in `fonts` and name the families Geist and Geist Mono.

```rust
let tokens: serde_json::Value = serde_json::from_str(include_str!("../../brand/tokens.json")).unwrap();
let theme = &tokens[if dark { "dark" } else { "light" }];
let page = rune::hex(theme["surface"]["page"].as_str().unwrap());
```

**CSS.** Join the path with hyphens and turn capitals into a hyphen and a small letter: `surface.page` is `--surface-page` and `overPicture.edge` is `--over-picture-edge`. Put `light` on `:root` and `dark` in `@media (prefers-color-scheme: dark)`. Write tiers as media queries, because custom properties do not work inside them.

```css
:root { color-scheme: light dark; --surface-page: #F7F6F3; --text-primary: #161513 }
@media (prefers-color-scheme: dark) { :root { --surface-page: #0B0B0C; --text-primary: #EDECE8 } }
```

## Status

Drawn as static pages in Chromium, in both themes: wall, caption, board with flow strip, inspector, pinboard, search, menu, notice, dialog, empty wall, landing page, claim states and profile card.

Written here but not drawn: public page header, wide screens in a flow, comparing flows, pinboard rings and alignment lines, a picture that fails to load, Repour in a caption, the empty states for Flows and Following, and "No answer".

No rule yet: covers for boards on Discover, and how style guides, fonts and video look on the wall.

Not built or tested: the app, web viewer and clipper do not follow this file yet. Motion, keyboard use, screen readers, real phones, Safari, Firefox and windows wider than 1920 are untested. `pour.sh` handles and the install line are designed, not live.
