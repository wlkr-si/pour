# Pour

Local-first visual boards, UI flows, and a decentralized taste network. Written in [Blood](https://github.com/anomalyco/blood) and [Rune](https://github.com/anomalyco/rune).

Save screenshots, UI flows, style guides, videos, fonts, and inspiration into plain folders on your own machine. Browse them in a native Rune desktop app or in your browser. When you want to share a board publicly, host your own library with `pour serve` or `pour export --static` and claim your `@handle` so others can follow, repour, and feed your visual boards into their coding agents.

> **Early alpha:** Pour is under active development. Protocol fields and CLI flags will change before `1.0`.

## Quick start

Requires [Blood](https://github.com/anomalyco/blood) (`0.0.21`) and Rust (`cargo`) for the native Rune window.

```sh
./tools/check
./build/pour --version
./build/pour status --json
```

## Documentation

- [Architecture and product spec](docs/spec.md)
- [Agent and contributor rules](AGENTS.md)
- [Issues](https://github.com/wlkr-si/pour/issues)

## License

[MIT](LICENSE)
