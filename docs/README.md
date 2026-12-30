# Pour manual

## Use Pour

[Start with one picture](../README.md#start-with-one-picture) on the web or in the Mac app. You can browse and keep a private library without signing in. [Claim a handle](https://pour.sh/claim) when you want a shareable profile.

- In [Discover](https://pour.sh/discover), try **claim a handle**. Pictures and matching boards appear separately. Open the picture, choose **Save** and check the creator link and preview before choosing a board. [Saved](https://pour.sh/discover?view=saved) keeps links and credits in this browser.
- On the Mac, go to **Discover → Community → Search public pictures**. Open the match, check the source and choose **Repour** to keep a copy with credit in a private board or Inbox. Saved copies work offline. **Follow** is a separate action.
- Return to [Following](https://pour.sh/discover?view=following) in the browser for the newest 24 pictures from already-listed public boards at the sites you follow. You can also open the boards themselves. Review a site move before following its new address.
- On the Mac, **Following** shows the pictures in your library’s private follow cache. Choose **Sync** to check for updates. Browser follows and Mac follows are separate, and the Mac cache refreshes when you ask it to.
- The [search and private save workflow](workflows.md#find-and-keep-one-public-picture) shows how to select one result by its source ID and hash from the CLI or MCP.
- Open [@mono’s First run flow](https://mono.pour.sh/b/mobile-onboarding-flow/?flow=onboarding), choose **Present** to step through the screens or **Share flow** for its link and text brief. Choose **Save flow** to review the source and ordered screens before saving to a private board in this browser.
- In [Saved](https://pour.sh/discover?view=saved), open a board and choose **Share board**. Keep the references you need and add **Use for** notes to the text or illustrated brief. **Download JSON** transfers the checked sources to Pour. For all browser boards use **Export JSON** in the Saved overview. Import numbered parts in order. A retry keeps the copies you already have.
- On the Mac, open a public board’s **Flow** or **Flows** in **Discover → Community**, or choose **View board flows** from a public picture. Check the sequence and destination, then choose **Save flow**. The saved flow is available offline in **Flows**.
- Try [Rainkeep](https://pour.sh/rain) and see how its agent used a print for framing, a style guide for type and the Fieldnote flow for progression.
- In the Mac app, [brief an agent from a private board selection](workflows.md#brief-an-agent-with-selected-references). For the whole board, choose **Share → Export Markdown with originals** and give the exported folder to your agent so it can see the images and read the flow steps.
- To publish just one board, use **Share → Review for publishing** on your Mac. Read the preview before confirming. You can serve the board from your own site or [export a static folder](self-hosting.md).

## Work with a local library

- [Keep a page address privately](workflows.md#keep-a-page-address-privately) as an offline bookmark with an optional title and caption. For screenshots and other page content, use [Clipper capture](clipper.md).
- Drop several images on the Mac Wall or choose **+ Save → Choose files…**. Review them, save to a private board and choose **New flow** to start with the saved screens in order. The [Mac intake workflow](workflows.md#make-a-flow-from-files-on-mac) includes the inspector command.
- Open Rune’s UI Theme Studio with **Palette → UI theme** or **Cmd+K → UI theme**. The [semantic UI theme workflow](workflows.md#18-semantic-ui-theme) shows how to inspect 11 tokens per mode with `pour theme`, check Light and Dark text contrast and export both previews on one [specimen card](self-hosting.md#ui-theme-specimen-card).
- Press **Cmd+K → Sample image** to sample a local file and copy its palette in the Image Sampler Studio.
- Open **Inspect font** from Rune’s command palette. The Font Inspector Studio shows a 100–900 weight ruler and OpenType tables. Export a 1600 × 900 Font Spec Card PNG in **Dark** or **Light**. For fixed-pitch detection, check `monospace` in `pour font FILE.ttf --json`.
- [Workflows](workflows.md) covers migration, flow capture, curation, design-token round trips, color, image and font inspection, library palettes, accessibility checks and offline handoff.
- [CLI and MCP reference](cli.md) lists commands, JSON responses, stable errors and the daemon socket protocol. See [MCP tools](cli.md#mcp-tools) for agent access.
- [Clipper](clipper.md) covers Chromium setup, screenshots, quotes, flow recording, typography, recent clips and offline capture.
- [Recipes](recipes.md) lists all 23 bundled Psychoscript recipes and explains how to write your own. Use `shadcn-theme.js` for theme CSS, `figma-variables.js` for light and dark variables in JSON and `brand-kit-md.js` for a Markdown brand kit.
- Choose **Share / Export** → **Slideshow HTML** in Rune to save a board as one file. The [offline slideshow guide](self-hosting.md#offline-html-slideshow) covers navigation and themes.

## Publish a library

- [Curating Discover](curation.md) explains source selection, visual review, duplicate checks, credit, publication and withdrawing work.
- [Self-hosting](self-hosting.md) covers live nodes behind Caddy and systemd, static exports, handle verification and backup recovery.
- [Open Pour Protocol](protocol.md) defines public node routes, registry schemas, cross-origin reads, peer mirrors, Starter Packs and portable board bundles.
- [Security and deployment](security.md) covers local permissions, Clipper credentials, archive verification, publication boundaries and production registry setup.

## Work on Pour

- [Architecture](architecture.md) traces the path from the [pure Blood core](architecture.md#blood-core) and [engine](architecture.md#blood-engine) to the [CLI, MCP, Rune app and nine served web assets](architecture.md#clients-and-assets). It also explains the library files and how local and public clients access them.
- [Benchmarks](benchmarks.md) gives measured CLI and Rune results with workloads, build revisions and reproduction steps.
- [Releasing](releasing.md) covers signing, packaging and the Mac update feed. [Mac updater](../update/README.md) explains how an update runs.
- [Contributing](../CONTRIBUTING.md) covers toolchains, repository conventions and verification.
- [Design system](../DESIGN.md) defines interface tokens, themes, typography and components.
- [Brand and interface](brand.md) describes the Monolith P, typography and layouts across the gallery, flow strip, inspector and profile.
- [Product spec](spec.md) records the original scope and roadmap.
