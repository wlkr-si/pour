---
version: alpha
name: Pour
description: A local-first visual library for collecting pictures, arranging boards and studying interface flows.
colors:
  surface-page: "#F7F6F3"
  surface-raised: "#FDFCFA"
  surface-sunken: "#EFEDE8"
  line-hairline: "#E3E0D9"
  line-strong: "#C9C5BB"
  text-primary: "#161513"
  text-secondary: "#625F58"
  text-tertiary: "#8C8880"
  control-hover: "#ECEAE4"
  control-pressed: "#E1DED6"
  action-rest: "#161513"
  action-hover: "#33312D"
  action-pressed: "#4A4741"
  action-text: "#F7F6F3"
  selection-fill: "#DAD5C8"
  selection-text: "#161513"
  over-picture-edge: "#1615131A"
  over-picture-scrim: "#16151366"
  focus: "#161513"
  danger: "#A32A1E"
  success: "#2B6843"
  brand-olive: "#98904A"
  brand-paper: "#F7F6F3"
  brand-obsidian: "#0B0B0C"
typography:
  display:
    fontFamily: Geist
    fontSize: 64px
    lineHeight: 68px
    fontWeight: 500
    letterSpacing: -2.56px
  displaySmall:
    fontFamily: Geist
    fontSize: 44px
    lineHeight: 48px
    fontWeight: 500
    letterSpacing: -1.76px
  title:
    fontFamily: Geist
    fontSize: 28px
    lineHeight: 32px
    fontWeight: 500
    letterSpacing: -0.7px
  heading:
    fontFamily: Geist
    fontSize: 16px
    lineHeight: 24px
    fontWeight: 500
    letterSpacing: -0.16px
  body:
    fontFamily: Geist
    fontSize: 14px
    lineHeight: 20px
    fontWeight: 400
    letterSpacing: 0px
  label:
    fontFamily: Geist
    fontSize: 14px
    lineHeight: 20px
    fontWeight: 500
    letterSpacing: 0px
  caption:
    fontFamily: Geist
    fontSize: 12px
    lineHeight: 16px
    fontWeight: 400
    letterSpacing: 0px
  code:
    fontFamily: Geist Mono
    fontSize: 12px
    lineHeight: 16px
    fontWeight: 400
    letterSpacing: 0px
  footer:
    fontFamily: Geist
    fontSize: 12px
    lineHeight: 18px
    fontWeight: 400
    letterSpacing: 0px
rounded:
  picture: 0px
  control: 6px
  panel: 10px
  round: 999px
spacing:
  "4": 4px
  "8": 8px
  "12": 12px
  "16": 16px
  "24": 24px
  "32": 32px
  "48": 48px
  "64": 64px
  "96": 96px
  "128": 128px
---

## Overview

Pour is a local-first library for collecting pictures, arranging boards and studying interface flows. Treat it like a quiet gallery. Give the first screen a single subject and let the pictures supply the colour.

## Colors

Use ink for the current view, focus and the main action. Keep olive in the Monolith P mark and app icon. Use secondary text for captions, placeholders and inactive links. Reserve tertiary text for disabled controls. Pair danger and success with words.

Keep saved colours intact across themes. A white screenshot stays white on Obsidian. Only the inside edge of a picture and the scrim behind a dialog may use transparency.

## Themes

Follow the system setting. Give warm Paper and dark Obsidian equal weight and keep the theme switch out of the header.

| Role | Paper | Obsidian |
| --- | --- | --- |
| surface-page | `#F7F6F3` | `#0B0B0C` |
| surface-raised | `#FDFCFA` | `#141415` |
| surface-sunken | `#EFEDE8` | `#060607` |
| line-hairline | `#E3E0D9` | `#232325` |
| line-strong | `#C9C5BB` | `#3D3D40` |
| text-primary | `#161513` | `#EDECE8` |
| text-secondary | `#625F58` | `#9C9A95` |
| text-tertiary | `#8C8880` | `#66655F` |
| control-hover | `#ECEAE4` | `#1A1A1C` |
| control-pressed | `#E1DED6` | `#252527` |
| action-rest | `#161513` | `#EDECE8` |
| action-hover | `#33312D` | `#D3D1CB` |
| action-pressed | `#4A4741` | `#B8B6AF` |
| action-text | `#F7F6F3` | `#0B0B0C` |
| selection-fill | `#DAD5C8` | `#333336` |
| selection-text | `#161513` | `#EDECE8` |
| over-picture-edge | `#1615131A` | `#FFFFFF1F` |
| over-picture-scrim | `#16151366` | `#000000A6` |
| focus | `#161513` | `#EDECE8` |
| danger | `#A32A1E` | `#F08A7C` |
| success | `#2B6843` | `#86C29C` |

## Typography

Set names, handles, dates and dimensions in Geist. Use Geist Mono only for commands, file paths and hex codes. Use medium weight for headings and controls, regular for reading. Avoid italics and decorative capitals.

Write Pour in sentences and pour.sh in addresses. Set both tightly in medium Geist. Keep a profile address on one line with the prefix in secondary text and the name in ink. On narrow cards, break before the handle. Use ink throughout at small sizes.

## Layout

Keep the header on the page ground at the top of the window. Align it with the gallery margins and show its bottom hairline only after scrolling.

**Wall and Discover.** Lay out an infinite 2D masonry canvas with occasional large pictures among smaller neighbours. Keep gutters even across tile boundaries. Pan in any direction and zoom around the pointer or pinch midpoint. Move the whole canvas together so a picture returns to the same place on the way back. Render only the visible area and a small margin beyond it. Keep zoom and recenter controls stationary and reachable by keyboard.

**Reading order.** Offer a linear alternative to the canvas. In a responsive grid, place saves in the shortest column, favour the left on close ties and keep keyboard order in saved order. Match the vertical gap to the gutter. Reserve each picture’s footprint while it loads.

**Pinboard.** Let people position pictures freely on a plain sunken ground. Show alignment guides only while dragging. Keep a band of ground around the selection ring so it stays visible where pictures overlap.

**Flows.** Match screen heights while preserving each screen’s proportions. Let part of the next screen show at the edge. Put notes below their screens and let stacked flows scroll independently.

**Landing page.** Pair *The Bedroom* with the claim form like a painting and its wall label. Align their lower edges on wide screens and stack the picture first on phones. Put the address field inside the sentence. Fit the address by measuring its width and reserve the message line so availability changes never move the button.

## Elevation & Depth

Separate surfaces with solid hairlines and rows with space. Give menus, dialogs and notices a stronger edge on a raised ground. Keep the wall still and undimmed when the inspector opens. Never use glass, blur, gloss, gradients or shadows.

## Shapes

Keep the original corners of each picture and draw the fine edge inside its bounds. Round controls slightly and floating panels more. Reserve circles for faces and dots. Never use ticket notches, dashed dividers or perforations.

Use the Monolith P once, beside the name on its baseline and clear of the pictures. Keep the arched column and square flat. On the bare mark, pair the olive column with an obsidian square on Paper and a paper square on Obsidian. For the app icon, use a paper column and obsidian square on an olive tile.

## Components

**Picture and inspector.** Show the picture alone at rest. On wide screens, reveal its name and palette dots below it on hover or keyboard focus without shifting the wall. For someone else’s picture, replace the dots with Repour. On touch and narrow screens, move those details into the inspector. Show the full uncropped image there. Use the last column on wide screens and a separate page on narrow ones.

**Palette.** Give swatches equal space and let their edges touch. Show lowercase hex codes below them in the inspector. Omit the hash in the label and include it when copying.

**Actions and focus.** Fill only the main action. Change flat fills or text colour on hover and press. Enlarge touch targets on phones and coarse pointers. Give keyboard focus and selected pictures the same offset ink ring. Give fields a secondary underline. Thicken it on focus or error, using ink for focus and danger for errors. Return focus to the opener when a layer closes.

**Version and updates.** Keep the version in the header as a caption before the actions. Use secondary text at rest and ink when an update needs a decision. In narrow windows shorten it to the number or the next action. Let it grow into the empty space on its left so nothing else moves. Put the decision in the Updates drawer, with one filled action at a time.

**Motion.** Fade pictures in as they load and keep the masonry layout still. With reduced motion, replace travel with short fades.

**Studio footer.** Keep the footer below the fold on every web page, even when the collection is empty. Centre Pour above the secondary line “©2026 [WLKR.SI](https://wlkr.si) · [GitHub](https://github.com/wlkr-si/pour) · [X](https://x.com/wlkrsi)”. Omit the footer from the desktop app.
