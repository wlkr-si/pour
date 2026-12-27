# Pour Clipper

## Install and connect

1. Start your library server with `pour serve`. The default address is `http://127.0.0.1:4190`.
2. In Chrome or another Chromium browser, open `chrome://extensions`, turn on **Developer mode**, and choose **Load unpacked**. Select the `clipper/` directory from your Pour checkout. Pin Pour Clipper to the toolbar if you want it within reach.
3. Open Pour Clipper. Enter the server’s port and paste the contents of `$POUR_HOME/clipper.token` into the token field. Choose **Connect**, then pick a board under **Save to**. If the list is empty, create a board in Pour and reconnect.

Keep the token private. Pour Clipper stores it on this device and sends it only to the local Pour server.

## Save from a page

| Action | Where to use it | Shortcut |
| --- | --- | --- |
| Clip the visible screenshot | Pour popup | Alt+Shift+P |
| Pick an element or region | Pour popup | Alt+Shift+E |
| Record the next flow step | While a flow is open | Alt+Shift+F |

On macOS, use Option for Alt. If your browser leaves a shortcut unassigned, set it at `chrome://extensions/shortcuts`.

- **Pick element / region.** Hover to see the size of an element. Click to save its visible bounds, or drag to draw a region. Press Escape to cancel.
- **Capture full page.** Save the page from the top as one PNG. Pour covers up to eight viewports and fewer on very large displays to stay under 40 million pixels. It hides fixed and sticky headers from later slices, then returns you to your starting scroll position.
- **Save a quote.** Highlight text, right-click it, and choose **Save selection as Pour quote**.
- **Save an image.** Right-click it and choose **Save image to Pour**. To pick from several, choose **Harvest page images** in the popup. It lists up to 30 visible images that are at least 200 × 200 pixels. Check the ones you want and choose **Save selected**.
- **Extract style guide.** Save a page’s visible colors, fonts, type sizes, radii, shadows and spacing.

## Record a flow

Use **Flow recorder** to collect an ordered, Mobbin-style walkthrough. Name the flow and app, then choose **Start flow**. Navigate through the screens and press Alt+Shift+F for each one. For a screen name or caption, enter it in the popup before choosing **Capture step**. Choose **Finish flow** when done. Cancelling the recording leaves the screens already saved on the board.

## Work offline

If Pour is unreachable, the clipper holds up to eight captures or quotes on this device, with a total limit of 8 MiB. The toolbar badge and popup show the pending count. Start the server again and choose **Retry queued**. **Clear queue** removes pending clips. A queued flow step must be retried or cleared before you continue recording.

If Pour rejects the token, re-pair with the current `clipper.token`. Saves rejected for an invalid token never enter the queue.
