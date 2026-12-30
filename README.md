# Pour

Keep a collection of images, everyday objects, type, and the small decisions that make a screen work. Put a note beside a picture. Save a whole signup flow in order. Give an agent the references that explain what you mean.

[Explore public boards](https://pour.sh/discover) · [Get Pour for Mac](https://pour.sh/download/mac) · [Claim a handle](https://pour.sh/claim)

## Start with one picture

Search [Van Gogh chair](https://pour.sh/discover?q=Van%20Gogh%20chair) in Discover. Open *The Bedroom* and save it for the yellow chair. You can follow [@atelier](https://pour.sh/@atelier) for more. [Saved](https://pour.sh/discover?view=saved) keeps your links and credits in this browser. Clearing site data removes them. Export the collection to keep a copy.

Choose **New mix** to see a different wall. Try [Swiss](https://pour.sh/discover?tag=swiss), [Bauhaus](https://pour.sh/discover?tag=bauhaus) or [graphic design](https://pour.sh/discover?tag=graphic%20design). Open a picture and choose **More like this** to find related images. Saves and follows help sort the wall on your device. The studio’s references link back to their sources. See [credits and reporting](https://pour.sh/rights) or [how the studio curates Discover](docs/curation.md).

On an Apple silicon Mac running macOS 15 or later, unzip Pour, move it to Applications, and open it. Drop images on the Wall to review and save them to a private board. Choose **New flow** after saving to start with the screens in review order. Later versions arrive inside the app. Click the version number in the header or choose **Pour → Check for Updates…**, then **Update** and **Restart Pour**. The library works offline without an account. **Discover** lets you review and keep public flows, pictures and boards with their source credits.

To keep a page address, choose **Save a link** on the empty Mac Wall or **+ Save → Link**. Paste the address, pick **Inbox** or another private board and choose **Save link**. The bookmark works offline. To save what the page shows, use [Clipper capture](docs/clipper.md).

[Following](https://pour.sh/discover?view=following) shows the newest 24 pictures it finds on already-listed public boards from the sites you follow in this browser. Open a picture or visit its board. Review any site move before following the new address. On Mac, Following reads your private cache. Choose **Sync** to check for new pictures. Follows are kept separately in each browser and Mac library.

To bring one browser board to the Mac, open it in Saved and choose **Share board → Download JSON**. To take all your boards, choose **Export JSON** on the Saved overview. Drop the file on the Wall or choose **⌘K → Import from web**. Review the boards, then choose **Import to private boards**. Pour retrieves the originals from their public sites. If Saved offers numbered parts, download and import each in order. Keep the files to retry unavailable items. Your follows stay in the browser.

## Give an agent something to look at

Try [Rainkeep](https://pour.sh/rain), a playable rain diary an agent made from three references. It used a Hiroshige print for framing, the style guide for type and the Fieldnote flow for progression. The brief and sources are below the demo.

An agent used the yellow chair from *The Bedroom* to make [this interactive catalogue](https://pour.sh/chair). Try the three paint finishes. The painting, credit and an example prompt are under the chair.

Open [@mono’s five-screen onboarding flow](https://mono.pour.sh/b/mobile-onboarding-flow/?flow=onboarding). Choose **Present** to step through it, then **Save flow** to check the creator and ordered screens before choosing a private browser board. Try **Skip for now** in [the prototype](https://pour.sh/first-run) to see how the library looks when a person skips importing pictures.

- **On the web**, open a board in [Saved](https://pour.sh/discover?view=saved) and choose **Share board**. Clear the selection, then pick a print for framing, a style guide for type and one flow for progression. Add a **Use for** note to each. Choose **Copy brief** for agent text or **Download visual brief** for illustrated HTML. **Download JSON** carries the selected sources for import. Leave all references checked to share the whole board.
- **On the Mac**, choose **Select** on the Wall, pick saves from one private board and choose **Design brief**. Add a flow if you need one. To hand over the entire board, choose **Share → Export Markdown with originals**. See [the walkthrough](docs/workflows.md#brief-an-agent-with-selected-references) for Mac, CLI and MCP steps.

## Share a board

A [handle](https://pour.sh/claim) gives you a profile you can share immediately. Connect your site when you have something to show. On your Mac, choose **Share → Review for publishing** and check the originals, captions and flows. **Publish this board** makes the board public in your library. A running site can serve it immediately. You can also [export a static site](docs/self-hosting.md) and upload the folder to your host. The registry verifies ownership, resolves your handle and lists public boards.

Open a published board or picture and choose **Share** to copy the link or a brief for an agent. For a private collection, connect a trusted local client to `pour mcp`. Try asking it to “find three references with the same blue, explain how each one uses it, and cite the originals.”

## Use the command line

The [installer](https://pour.sh/install) checks the release archive against its checksum. The Mac archive includes the Rune app. Run the installer again to update a copy it installed. An x86-64 Linux command-line archive is available for self-hosting.

```sh
curl -fsSL https://pour.sh/install | sh
export PATH="$HOME/.local/bin:$PATH"
```

Find one signup screen and preview a private copy from @mono’s site. Check the picture, source and Inbox, then repeat the repour without `--dry-run` to keep the picture with its credit.

```sh
pour init
pour discover --items "claim a handle" --json
pour repour https://mono.pour.sh/b/mobile-onboarding-flow/4cb49e28a71590bd --handle mono \
  --hash 4cb49e28a71590bd28c96f3b4b470fa0298058ac17d3abd585b4c01756c8294e \
  --require-private --dry-run --json
```

To bookmark a page without fetching it, use `pour link "https://example.org/reference" --json`. Use `pour following --recent --json` to read recent pictures from your followed cache offline or `pour save ./reference.png` to keep a local image of your own. The default library is `~/.pour`. Set `POUR_HOME` to keep a separate library. Use `pour describe --json` for the command contract or [read the CLI and MCP guide](docs/cli.md).

## Build and verify

The current version is **0.10.0**. Run `pour version --json` or look in the header of the Mac app to see which version you have. `pour update check --json` looks for a newer one.

The [Blood](https://github.com/anomalyco/blood) 0.0.21 engine stores your library in plain folders with a rebuildable SQLite index. A small [Blood 0.0.26 helper](update/README.md) updates the Mac app. [Rune](https://github.com/anomalyco/rune) draws the Mac window. [Psychoscript](https://github.com/anomalyco/psychoscript) runs optional recipes. See [Contributing](CONTRIBUTING.md) for prerequisites.

```sh
POUR_JOBS=4 ./tools/check
```

For the engine alone, run `POUR_JOBS=4 ./tools/check --core`. With Node.js 22 or newer, run `./tools/check --scripts` to check the web and deployment scripts. The [network demo](tools/demo-network) uses temporary libraries, a real registry and creator sites.

[Manual](docs/README.md) · [Clipper](docs/clipper.md) · [Open Pour Protocol](docs/protocol.md) · [Releasing](docs/releasing.md) · [Project decisions](wiki/index.md) · [MIT license](LICENSE)
