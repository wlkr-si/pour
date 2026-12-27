# Pour v1.13 manual

## Use Pour

- [Workflows](workflows.md) covers migration, flow capture, curation, design-token round trips, color, image and font inspection, library palettes, accessibility checks and offline handoff.
- [CLI and MCP reference](cli.md) lists commands, JSON responses, stable errors and the daemon socket protocol. Find all [71 MCP tools](cli.md#mcp-tools) there.
- [Clipper](clipper.md) covers Chromium setup, screenshots, quotes, flow recording, recent clips, contrast badges and the offline queue. See the [Clipper v1.0 feature summary](../README.md#chromium-clipper-v10) for the CSS round trip and capture options.
- [Recipes](recipes.md) lists all 20 bundled Psychoscript recipes and explains how to write your own. It includes `ios-uikit.js` for adaptive Apple colors, `android-compose.js` for Material 3 color schemes and `changelog-md.js` for a Markdown design changelog.

## Publish a library

- [Self-hosting](self-hosting.md) covers live nodes behind Caddy and systemd, static exports, handle verification and backup recovery.
- [Open Pour Protocol](protocol.md) defines public node routes, registry schemas, cross-origin reads, peer mirrors, Starter Packs and portable board bundles.
- [Security and deployment](security.md) covers local permissions, Clipper credentials, archive verification, publication boundaries and production registry setup.

## Work on Pour

- [Architecture](architecture.md) maps the v1.13 source from the [pure Blood core](architecture.md#blood-core) and [engine](architecture.md#blood-engine) to the [CLI, MCP, Rune app and nine served web assets](architecture.md#clients-and-assets). It also explains the library files and how local and public clients access them.
- [Benchmarks](benchmarks.md) gives measured CLI and Rune results with workloads, build revisions and reproduction steps.
- [Contributing](../CONTRIBUTING.md) covers toolchains, repository conventions and verification.
- [Design system](../DESIGN.md) defines interface tokens, themes, typography and components.
- [Brand and interface](brand.md) describes the Monolith P, typography and layouts across the gallery, flow strip, inspector and profile.
- [Product spec](spec.md) records the original scope and roadmap.
