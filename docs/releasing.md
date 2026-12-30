# Release Pour

One command builds each package. Another publishes them on GitHub and updates the Mac feed at [wlkr.si/release](https://wlkr.si/release). Building from source needs neither.

## Prepare

1. Set the same version in `core/lib.blood`, `app/Cargo.toml`, `app/Cargo.lock` and `README.md`.
2. Write `docs/releases/VERSION.md`. The first line is a `##` heading and becomes the release title.
3. Run `POUR_JOBS=4 ./tools/check`, commit and push to `main`.

## Build

On an Apple silicon Mac with Xcode tools, set `POUR_SIGN_IDENTITY` to the Developer ID Application fingerprint. Set `POUR_SIGN_KEYCHAIN` when the identity is in a separate keychain. Supply `NOTARY_PROFILE`, or `ASC_KEY_PATH`, `ASC_KEY_ID` and `ASC_ISSUER_ID`.

```sh
tools/release build --out build/release
```

This builds the app, its CLI and the updater from one clean commit, signs them, notarizes and staples the app, and writes `Pour-macOS-arm64.zip` and the Mac archive. Both contain the same signed app. An interrupted build resumes with the same Apple submission.

Build the Linux archive on x86-64 Linux from the same commit with `tools/release-archive --core --version vVERSION`, or package a CLI from the `blood` stage of the [Dockerfile](../Dockerfile) with `POUR_BIN`. Put it in the same output folder and run `tools/release verify`.

## Publish

```sh
tools/release publish --dry-run
tools/release publish
```

The command checks both Mac packages, creates a draft, compares GitHub’s SHA-256 digests and publishes the release. It then runs the studio’s `wlkr-release` operator from `../release`, or the path in `WLKR_RELEASE`, to preview, publish and verify the stable feed. The operator checks the public ZIP again before Macs see it. If the feed step stops, fix the cause and run `tools/release feed`.

Afterward, download the public files in a new folder and run `shasum -a 256 -c SHA256SUMS.txt`. Check [the feed](https://wlkr.si/release/pour/desktop/stable.json), `https://pour.sh/download/mac` and `https://pour.sh/install`. Both addresses follow the latest GitHub release. Pour has no Homebrew cask.

Ship a fix under a new version. Never replace a published file or move a tag.
