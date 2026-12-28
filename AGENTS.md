# Pour

Read [docs/spec.md](docs/spec.md) first.

## Hard rules

- **Anomaly stack first:** use [Blood](https://github.com/anomalyco/blood) (`0.0.21`) for the core, engine, daemon, CLI, HTTP server, and MCP server; [Rune](https://github.com/anomalyco/rune) (`rev = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a"`, `features = ["tooling"]`) for the native desktop app; and [Psychoscript](https://github.com/anomalyco/psychoscript) for user recipes and exporters. Rust is only for what Rune needs.
- **Agent-operable to the level of Hex and Body:** every feature and piece of state gets a CLI command with `--json` output, stable error `code`s, and stable exit codes in the same change that adds it to the UI. The Rune app exposes Rune's inspector socket, launches with `RUNE_OPEN_INACTIVE=1`, never steals window focus, and supports offscreen `pour shot` PNG + text tree capture and `pour window` driving (`press`, `type`, `key`, `scroll`, `wait`). Every interactive control carries a plain, lasting key.
- **One core:** `core/` stays pure (no files, clock, network, or processes). State, validation, storage, indexing, and protocol sync live in `engine/`. The Rune window, CLI, HTTP server, and MCP server all call the same engine.
- **No comments in code:** do not write code comments beyond what tools strictly require. Delete any comments you find.
- **No automated test suites:** do not add unit/integration test harnesses or `*_tests.blood` suites. Verify every milestone with `./tools/check` (`blood check`, `blood lint`, `blood build`, `cargo fmt --check`, `cargo clippy -- -D warnings`) and real end-to-end runs against a real library, real HTTP nodes, real headless Rune `shot` PNGs, and real browser checks.
- **No unaudited production auth crypto in Blood:** Blood's `std.crypto` and `pkg/tls` are pre-alpha. Use Clerk (with a local dev-auth fallback when `CLERK_PUBLISHABLE_KEY` / `CLERK_SECRET_KEY` are unset) for the public handle-claim registry, and verify node ownership via `/.well-known/pour.json` challenge tokens over HTTP/HTTPS.
- **Public repository hygiene:** this repository is public from the first commit. Never commit personal paths, machine names, emails, secrets, tokens, or private user data.
- **Web page footer:** every web page served by Pour ends with the clean studio footer: `Pour` then `©2026 WLKR.SI · GitHub · X` below the fold, with GitHub pointing to `https://github.com/wlkr-si/pour`. Never write "Part of WLKR.SI" and put no studio badge in the README.
- **Design quality:** never use ticket-style notches or dashed perforation dividers. Fix unclear layouts instead of adding helper text. Keep web dev controls out of the chrome. Keep the interface editorial, gallery-first, and calm so the visual saves are the hero.
- **Discover:** give a first-time visitor a varied wall of source-linked images, including Swiss Style and Bauhaus. Include contemporary graphic design, and keep the wall varied across visits with an empty library and no follows. Keep preferences on the visitor’s device. Check that a visitor can keep scrolling, filter by style, find similar images and save a reference with its credit intact.
- **Keep the Mac responsive:** stagger heavy parallel Cargo/Blood builds (`POUR_JOBS=4`).
