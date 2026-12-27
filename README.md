# Pour

Keep a collection of images, everyday objects, type, and the small decisions that make a screen work. Put a note beside a picture. Save a whole signup flow in order. Give an agent the board so it can see what you mean.

[Explore public boards](https://pour.sh/discover) · [Get Pour for Mac](https://pour.sh/download/mac) · [Claim a handle](https://pour.sh/claim)

## Start with one picture

Search [Van Gogh chair](https://pour.sh/discover?q=Van%20Gogh%20chair) in Discover. Open *The Bedroom* and save it for the yellow chair. You can follow [@atelier](https://pour.sh/@atelier) for more. [Saved](https://pour.sh/discover?view=saved) keeps your links and credits in this browser. Clearing site data removes them. Export the collection to keep a copy.

On an Apple silicon Mac running macOS 15 or later, unzip Pour, move it to Applications, and open it. Drop an image on the Wall or choose **Create a board**. The library works offline without an account. **Discover** lets you follow a creator and **Repour** copies an item or board to your library with its source.

To bring one browser board to the Mac, open it in Saved and choose **Share board → Download JSON**. To take all your boards, choose **Export JSON** on the Saved overview. Drop the file on the Wall or choose **⌘K → Import from web**. Review the boards, then choose **Import to private boards**. Pour retrieves the originals from their public sites. If Saved offers numbered parts, download and import each in order. Keep the files to retry unavailable items. Your follows stay in the browser.

## Give an agent something to look at

An agent used the yellow chair from *The Bedroom* to make [this interactive catalogue](https://pour.sh/chair). Try the three paint finishes. The painting, credit and an example prompt are under the chair.

An agent also read [five mobile onboarding screens](https://mono.pour.sh/b/mobile-onboarding-flow/) in order. One screen offered a way to skip importing pictures, but the next showed a full library. Try **Skip for now** in [the prototype](https://pour.sh/first-run) to see the missing state.

- **On the web**, open one Saved board and choose **Share board → Copy brief**. Review the links and credits before pasting them into a chat.
- **On the Mac**, choose **Share → Export Markdown with originals** and give your agent the whole exported folder. It contains a Markdown guide, the board’s files and any flows in order. To share just the text, choose **Copy text brief for an agent**.

## Share a board

A [handle](https://pour.sh/claim) gives you a profile you can share immediately. Connect your site when you have something to show. On your Mac, choose **Share → Review for publishing** and check the originals, captions and flows. **Publish this board** makes the board public in your library. A running site can serve it immediately. You can also [export a static site](docs/self-hosting.md) and upload the folder to your host. The registry verifies ownership, resolves your handle and lists public boards.

Open a published board or picture and choose **Share** to copy the link or a brief for an agent. For a private collection, connect a trusted local client to `pour mcp`. Try asking it to “find three references with the same blue, explain how each one uses it, and cite the originals.”

## Use the command line

The [installer](https://pour.sh/install) checks the release archive against its checksum. The Mac archive includes the Rune app. An x86-64 Linux command-line archive is available for self-hosting.

```sh
curl -fsSL https://pour.sh/install | sh
export PATH="$HOME/.local/bin:$PATH"
```

Find one signup screen and make a private copy with its source. You can do this without following the creator.

```sh
pour init
pour discover --items "claim a handle" --json
pour repour @mono/mobile-onboarding-flow/4cb49e28a71590bd \
  --hash 4cb49e28a71590bd28c96f3b4b470fa0298058ac17d3abd585b4c01756c8294e \
  --require-private --json
pour board show inbox --json
```

Use `pour save ./reference.png` with a local image of your own. The default library is `~/.pour`. Set `POUR_HOME` to keep a separate library. Use `pour describe --json` for the command contract or [read the CLI and MCP guide](docs/cli.md).

## Build and verify

The [Blood](https://github.com/anomalyco/blood) 0.0.21 engine stores your library in plain folders with a rebuildable SQLite index. [Rune](https://github.com/anomalyco/rune) draws the Mac window. [Psychoscript](https://github.com/anomalyco/psychoscript) runs optional recipes. See [Contributing](CONTRIBUTING.md) for prerequisites.

```sh
POUR_JOBS=4 ./tools/check
```

For the engine alone, run `POUR_JOBS=4 ./tools/check --core`. With Node.js 22 or newer, run `./tools/check --scripts` to check the web and deployment scripts. The [network demo](tools/demo-network) uses temporary libraries, a real registry and creator sites.

[Manual](docs/README.md) · [Clipper](docs/clipper.md) · [Open Pour Protocol](docs/protocol.md) · [Project decisions](wiki/index.md) · [MIT license](LICENSE)
