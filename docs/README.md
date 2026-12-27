# Pour v1.14 manual

## Use Pour

Start with the [v1.14 highlights](../README.md#whats-in-v114) for Pinboard controls, library-wide palettes and color vision simulations. See how [Rune and the daemon](architecture.md#local-interfaces-and-locks) handle font inspection and slideshow export.

- Open **Inspect font** from Rune’s command palette. The Font Inspector Studio shows a 100–900 weight ruler and OpenType tables. Export a 1600 × 900 Font Spec Card PNG in **Dark** or **Light**.

- [Workflows](workflows.md) covers migration, flow capture, curation, design-token round trips, color, image and font inspection, library palettes, accessibility checks and offline handoff.
- [CLI and MCP reference](cli.md) lists commands, JSON responses, stable errors and the daemon socket protocol. Find all [72 MCP tools](cli.md#mcp-tools) there, including `export_slideshow`.
- [Clipper](clipper.md) covers Chromium setup, screenshots, quotes, flow recording, recent clips, contrast badges and the offline queue. See the [Clipper v1.0 feature summary](../README.md#chromium-clipper-v10) for the CSS round trip and capture options.
- [Recipes](recipes.md) lists all 23 bundled Psychoscript recipes and explains how to write your own. Use `shadcn-theme.js` for theme CSS, `figma-variables.js` for light and dark variables in JSON and `brand-kit-md.js` for a Markdown brand kit.
- Choose **Share / Export** → **Slideshow HTML** in Rune to save a board as one file. The [offline slideshow guide](self-hosting.md#offline-html-slideshow) covers navigation and themes.

## Publish a library

- [Self-hosting](self-hosting.md) covers live nodes behind Caddy and systemd, static exports, handle verification and backup recovery.
- [Open Pour Protocol](protocol.md) defines public node routes, registry schemas, cross-origin reads, peer mirrors, Starter Packs and portable board bundles.
- [Security and deployment](security.md) covers local permissions, Clipper credentials, archive verification, publication boundaries and production registry setup.

## Work on Pour

- [Architecture](architecture.md) maps the v1.14 source from the [pure Blood core](architecture.md#blood-core) and [engine](architecture.md#blood-engine) to the [CLI, MCP, Rune app and nine served web assets](architecture.md#clients-and-assets). It also explains the library files and how local and public clients access them.
- [Benchmarks](benchmarks.md) gives measured CLI and Rune results with workloads, build revisions and reproduction steps.
- [Contributing](../CONTRIBUTING.md) covers toolchains, repository conventions and verification.
- [Design system](../DESIGN.md) defines interface tokens, themes, typography and components.
- [Brand and interface](brand.md) describes the Monolith P, typography and layouts across the gallery, flow strip, inspector and profile.
- [Product spec](spec.md) records the original scope and roadmap.
