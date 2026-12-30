# Contributing to Pour

Start with the [manual](docs/README.md) and [architecture](docs/architecture.md). When fixing a bug, include the steps that reproduce it and the behavior you see after the change. Public issues and pull requests should use the demo fixtures in `examples/demo` or examples created for the report.

## Set up the checkout

- Install [Blood 0.0.21](https://github.com/anomalyco/blood) and Clang 16 or newer for the core, engine and CLI. The first build fetches the pinned Blood packages. The tools set `BLOOD_TOOLCHAIN` to this version because newer Blood launchers refuse an older pin by default.
- Install Blood 0.0.26 on a Mac for the [updater](update/README.md).
- Install Rust and Cargo, including `rustfmt` and `clippy`, for the Rune desktop app in [`app/`](app/Cargo.toml).
- Install Node.js 22 or newer for script checks and the optional capture and Clerk adapters. Headless capture also needs Chrome or Chromium. See [self-hosting](docs/self-hosting.md) for adapter setup.
- Have Bash, Python 3, `jq` and `curl` available for the demo network. The benchmark also uses Python's SQLite and zlib modules.

## Verify a change

Run these from the repository root. Choose the checks that cover the surfaces you changed.

| Command | What it verifies |
| --- | --- |
| `POUR_JOBS=4 ./tools/check --core` | Checks, lints and builds the Blood CLI, then compares the bundled agent guide with its source. |
| `./tools/check --scripts` | Checks the served web assets, JavaScript, Clipper manifest, shell syntax and public-repo hygiene. |
| `./tools/check` | Runs the core and script checks, plus formatting and Clippy for the Rune app. |
| `./tools/demo-network` | Exercises the built CLI with disposable libraries, a local registry, HTTP nodes and Chromium capture. |
| `./tools/bench` | Measures the built CLI with a disposable generated library. See the [benchmark guide](docs/benchmarks.md) for the separate Rune run. |

Keep build parallelism at four jobs on shared machines. Use a disposable `POUR_HOME` for manual checks. Verify changes end to end with a real library and the entry point people use. For a desktop change, drive the Rune controls and inspect the offscreen `pour shot` PNG and text tree. For a web change, check the page in a browser and inspect the HTTP response where relevant. Include the command, output or screenshot that shows the behavior. Keep verification in builds, linters and reproducible end-to-end runs in place of adding unit or integration test suites.

## Repository conventions

- Write code without comments except tool-required directives such as shebangs. Keep the core pure and put storage, indexing and sync in the engine shared by the CLI, HTTP, MCP and Rune.
- Give each new operation a CLI entry point with JSON output and stable errors. Give each new Rune control a stable key so it can be driven without pointer coordinates. See the [CLI reference](docs/cli.md).
- Preserve the nine served `web/` assets checked by [`tools/check`](tools/check). The shared assets are `mark.svg`, `styles/pour.css` and `pour.js`. The node, claim and discover views each have one HTML and one JavaScript file. Keep additional examples and development pages outside that served set.
- Use the tokens in [DESIGN.md](DESIGN.md) and the [brand guide](docs/brand.md) for the interface and Monolith P mark. Keep the imagery central and let spacing and hierarchy do the work.
- Keep personal paths, machine names, private email addresses, credentials and real library data out of commits, fixtures, logs and screenshots. Inspect the evidence you attach before posting it publicly.
