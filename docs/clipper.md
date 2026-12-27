# Pour Clipper

## Install and connect

1. Start your library server with `pour serve`. The default address is `http://127.0.0.1:4190`.
2. In Chrome or another Chromium browser, open `chrome://extensions`, turn on **Developer mode**, and choose **Load unpacked**. Select the `clipper/` directory from your Pour checkout. Pin Pour Clipper to the toolbar if you want it within reach.
3. Open Pour Clipper. Enter the server’s port and paste the contents of `$POUR_HOME/clipper.token` into the token field. Choose **Connect**, then pick a board under **Save to**. If the list is empty, create a board in Pour and reconnect.

Keep the token private. Pour Clipper stores it on this device and sends it only to the local Pour server.

With six or more boards, type part of a title or slug in **Filter boards**. The picker keeps the current board if it matches or selects the first match. Press Enter to choose it, or save directly. **Clear** or Escape restores the list. Pour remembers your board for each site. An active flow keeps its original board.

## Save from a page

| Action | Where to use it | Shortcut |
| --- | --- | --- |
| Clip the visible screenshot | Pour popup | Alt+Shift+P |
| Pick an element or region | Pour popup | Alt+Shift+E |
| Record the next flow step | While a flow is open | Alt+Shift+F |

On macOS, use Option for Alt. If your browser leaves a shortcut unassigned, set it at `chrome://extensions/shortcuts`.

The popup shows up to six colors from the visible page and its primary font on pages Pour can inspect. Hover over or focus a swatch in the palette or style guide to see its WCAG 2.1 contrast against Paper (`#F5F4F1`) and Obsidian (`#181817`). Grades use the unrounded ratio for normal text. AAA starts at 7:1, AA at 4.5:1 and Low falls below 4.5:1. Click a palette swatch or a style guide hex code to copy it.

Press **Cmd+Enter** on macOS or **Ctrl+Enter** in the selected quote card to save the quote. In **Tags**, **Section** or **Rationale**, the same shortcut runs the highlighted action, normally **Clip visible screenshot**. Enter still adds a line in a quote.

- **Pick element / region.** Hover to see the size of an element. Click to save its visible bounds, or drag to draw a region. Press Escape to cancel.
- **Capture full page.** Save the page from the top as one PNG. Pour covers up to eight viewports and fewer on very large displays to stay under 40 million pixels. It hides fixed and sticky headers from later slices, then returns you to your starting scroll position.
- **Selected quote.** Highlight text before opening Pour. Edit the quote and the suggested attribution (page author or title), or clear the attribution. **Save quote** includes the page URL, tags and section. Choose **Dismiss** or press Escape to skip the quote. You can also right-click highlighted text and choose **Save selection as Pour quote**.
- **Save an image or SVG.** Right-click an image and choose **Save image to Pour**, or open **Harvest page** in the popup. **Images** lists visible images at least 200 × 200 pixels. **SVGs** lists visible inline vectors at least 16 × 16 pixels, with scripts, event handlers, external links and unsafe styles removed. Each view lists up to 30 distinct assets. Check the ones you want and choose **Save selected**.
- **Style guide.** Expand the preview beside the page font to inspect display, body and monospace fonts, type sizes, spacing and corner radii. Uncheck colors to exclude them, keeping at least one. **Save style guide** uses your choices even after you collapse the preview. Save directly without opening it to include all detected colors.
- **Copy CSS.** In the expanded style guide, copy the checked colors, detected font stacks, spacing and radii as CSS variables in a `:root` block. Paste it into a stylesheet or save it as `theme.css` and run `pour import --css theme.css --board inspiration`.

Use **Tags** (comma-separated) and **Section** to organize clips and quotes. Pour remembers both fields separately for the last 50 hostnames with saved values. Right-click saves use the values from the popup for that hostname. Clear the fields to remove the remembered values. Tag and section names cannot start with `--`.

Use **Rationale (optional)** to add a caption to a screenshot, region or selected harvested assets. The field clears when the clip is saved or queued and starts empty each time you open the popup. A rationale can use up to 2,048 UTF-8 bytes and cannot start with `--`.

## Recent clips

**Clipped earlier** appears beside **Save to** when Recent includes a saved clip from this page on the selected board. You can still clip it again. Recent matches the page’s origin and path, ignoring query strings and fragments. Queued clips count only after a successful retry.

Expand **Recent** at the bottom of the popup to see the last eight saves on this device. Each row shows the kind, title, board and **Saved** or **Queued** status. Choose the board slug to open it in a new tab on the original local port. A successful retry updates the queued entry. **Clear** empties this history and leaves your boards and offline queue intact.

## Record a flow

Use **Flow recorder** to collect an ordered, Mobbin-style walkthrough. Name the flow and app, then choose **Start flow**. Navigate through the screens and choose **Capture step** or press Alt+Shift+F for each one. Edit each captured step’s **Screen name**, **Caption** and **Interaction** in the popup. Edits stay with the recording when you close the popup. **Remove** drops a step from the flow. Choose **Finish flow** to save the annotated sequence. Removing a step or cancelling the recording leaves the screens already saved on the board.

## Work offline

If Pour is unreachable, the clipper holds up to eight captures or quotes on this device, with a total limit of 8 MiB. The toolbar badge and popup show the pending count. Start the server again and choose **Retry queued**. **Clear queue** removes pending clips. A queued flow step must be retried or cleared before you continue recording.

If Pour rejects the token, re-pair with the current `clipper.token`. Saves rejected for an invalid token never enter the queue.
