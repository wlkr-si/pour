# Publish a Pour library

A public node serves the boards you publish, their original media and source URLs. Review those boards first. Private and unlisted boards stay out of the node and static export. Use a site origin dedicated to Pour.

Install the command on macOS (Apple silicon) or Linux (x86-64 or ARM64).

```sh
curl -fsSL https://pour.sh/install | sh
export PATH="$HOME/.local/bin:$PATH"
```

The installer checks the archive against the release's SHA-256 manifest and switches the active release after extraction. Set `POUR_VERSION` in the installer process to select a specific GitHub release tag.

## 1. Run a creator node

Set the HTTPS origin on the library, publish a board and preview it locally.

```sh
pour init --handle gallery --node-url https://node.example.com
pour board publish studio
pour profile --bio "A collection of material and type studies." --website https://example.com --pin-boards studio
pour serve --port 4190
```

The live node serves your bio, website and public pinned boards in `/.well-known/pour.json` and `/profile.json`. Verified boards carry the creator bio in the registry's `/api/discover` listings. Refresh the registry listing after editing your profile.

On a Linux host with systemd and Caddy, run the following commands from a Pour source checkout matching the installed release. Copy your library to the host first if it lives elsewhere. For the first install, seed systemd's state directory from that library.

```sh
sudo install -d -m 0755 /usr/local/share/pour
sudo cp -R "$HOME/.local/pour/current/." /usr/local/share/pour/
sudo install -d -m 0700 /var/lib/private /var/lib/private/pour-node
sudo cp -R "${POUR_HOME:-$HOME/.pour}/." /var/lib/private/pour-node/
sudo install -m 0644 deploy/systemd/pour-node.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now pour-node
```

Keep `web/`, `engine/` and `recipes/` at the same level as `bin/`. Pour resolves web assets and adapters from the executable's location. Restart the service after copying a newer release.

Add the creator block from [the Caddyfile](../deploy/Caddyfile) to your Caddy configuration and replace `node.example.com` with your hostname. Point its DNS at the server and allow inbound TCP 80 and 443 for Caddy. Reload Caddy. Pour listens on loopback, and Caddy handles HTTPS and immutable media caching.

```sh
sudo caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile
sudo systemctl reload caddy
curl -fsS https://node.example.com/.well-known/pour.json
curl -fsS https://node.example.com/profile.json
journalctl -u pour-node -n 30
```

Public board pages advertise `/oembed.json` with a `rel="alternate"` link of type `application/json+oembed`. Pass the full public board URL to the endpoint. Public board poster PNGs are served under `/b/<board>/sheet.png`.

```sh
curl -fsSG --data-urlencode 'url=https://node.example.com/b/studio/' https://node.example.com/oembed.json
curl -fsS https://node.example.com/b/studio/sheet.png -o studio.png
```

## 2. Deploy a static node

Before exporting, publish the boards and set the profile on the library you will deploy. Run the export into a new or empty directory.

```sh
pour export --static public --strip-exif --with-sheets
```

`--strip-exif` removes camera fields from exported records and strips JPEG APP1 and APP13 metadata from the exported copies. `--with-sheets` writes a poster at `b/<board>/sheet.png` for each public board and sets `sheets: true` in the manifest. The live node handles oEmbed requests. A static host can serve the exported sheets and profile directly.

Deploy the export at the root of a site and keep `.well-known/pour.json`. The site's HTTPS origin must match the library's `--node-url`.

**GitHub Pages.** Start with a public repository for the free plan. Put a separate, public-only Pour library in `library/` so the repository itself contains only material you intend to share. Copy [the workflow](../deploy/github-pages/pour-publish.yml) to `.github/workflows/pour-publish.yml`. It uses both export flags shown above. In **Settings → Pages**, set the source to **GitHub Actions**. Use a user or organization root site or configure a custom domain. A project site served under a repository subpath cannot serve Pour's root-relative URLs. Run **Publish Pour node** from **Actions**. Set the optional repository variable `POUR_VERSION` to pin the CLI release.

**Cloudflare Pages.** Create a Pages Direct Upload project and deploy the export with `npx wrangler pages deploy public --project-name pour-library`. Keep the generated `_headers` file so Pages applies the media headers.

After either deployment, fetch the public manifest and open a board. Re-export and redeploy to publish updates.

```sh
curl -fsS https://node.example.com/.well-known/pour.json
pour follow https://node.example.com
```

## 3. Run the handle registry

The registry resolves handles and indexes verified creator nodes. Keep its state separate from creator libraries. Use a production Clerk instance for the registry origin and enable your preferred sign-in providers.

Copy the installed release to `/usr/local/share/pour/` as above. With Node.js 22 or newer on the service PATH, install the locked dependencies for the bundled Clerk adapter.

```sh
sudo npm --prefix /usr/local/share/pour/engine/clerk ci --omit=dev --ignore-scripts
sudo install -d -m 0700 /etc/pour
sudoedit /etc/pour/registry.env
```

Fill in the values from your Clerk instance. Use its Frontend API HTTPS origin for the JWKS URL.

```ini
POUR_REGISTRY=https://pour.sh
CLERK_PUBLISHABLE_KEY=pk_live_REPLACE_ME
CLERK_SECRET_KEY=sk_live_REPLACE_ME
CLERK_JWKS_URL=https://clerk.example.com/.well-known/jwks.json
```

```sh
sudo chmod 0600 /etc/pour/registry.env
sudo install -m 0644 deploy/systemd/pour-registry.service /etc/systemd/system/
sudo install -m 0644 deploy/install.sh /usr/local/share/pour/install.sh
sudo systemctl daemon-reload
sudo systemctl enable --now pour-registry
```

Add the registry block from [the Caddyfile](../deploy/Caddyfile). If you use your own hostname, change both the Caddy site address and `POUR_REGISTRY`, and configure Clerk for that origin. Validate and reload Caddy as above. Check `/api/config` for the Clerk publishable key and `/install` for the CLI installer. The service requires the Clerk settings before startup. Back up its state directory separately from the environment file.

The service starts `pour registry serve --port 4191` on `127.0.0.1:4191` with `POUR_TRUST_PROXY=1`. Keep Caddy as the public entry point. Caddy replaces any incoming `X-Forwarded-For` value with the direct client's address using `header_up X-Forwarded-For {remote_host}`. Pour groups rate limits by that address. Keep the backend port private and leave `--public` off.

Pour uses `engine/clerk/verify.mjs` from the installed release. If you keep the adapter elsewhere, set `POUR_CLERK_ADAPTER` in `/etc/pour/registry.env` to the script's absolute path and install its locked dependencies beside it.

To register a creator node, claim its handle on the registry, then set the issued token in the creator library and publish the updated manifest.

```sh
pour init --handle gallery --node-url https://node.example.com --claim-token REPLACE_ME
```

For a static node, export and deploy again. For a systemd node, update the service's state library. Submit the node URL for verification in the registry.

After publishing changes on a verified node, run `pour registry refresh` with `POUR_REGISTRY` set to the registry's HTTPS origin and `POUR_SESSION` supplied in the environment. Registry operators can run `POUR_HOME=/var/lib/pour-registry /usr/local/share/pour/bin/pour registry refresh --all` with access to the registry state and its Clerk environment. Offline nodes keep their last verified listing.

## Capture webpages

`pour clip-url` uses Node.js 22 or newer and a local Chrome or Chromium executable. The default adapter is `engine/capture.mjs` from the installed release. Set `POUR_CAPTURE_ADAPTER` to an absolute script path to use a different adapter, or `POUR_CHROMIUM` to point the bundled adapter at a specific browser executable.

## Use the bundled recipes

The self-hosting installer places the ten built-in scripts under `$HOME/.local/pour/current/recipes/`. Pass a script path to `pour recipe` for any board in your library.

```sh
pour recipe studio "$HOME/.local/pour/current/recipes/contrast-audit.js" --out contrast.json
```

On macOS, the desktop bundle also ships them under `Pour.app/Contents/Resources/recipes/`. See the [recipe guide](recipes.md) for available scripts and their output formats.

## Release assets

On each supported host, run `tools/release-archive --core --version v0.6.0` from a checkout of the release source. Python 3 is required. The command defaults to `build/release/` and builds the CLI in a temporary directory. Use `--out DIR` to choose another output directory or set `POUR_BIN` to package an existing executable, such as a signed macOS helper. Use the same release tag on all hosts.

The builder writes `pour-<version>-<host>.tar.gz` for `macos-arm64`, `linux-x86_64` or `linux-arm64`, and writes `SHA256SUMS.txt` for the archives of that version already in the output directory. For a combined manifest, put the other two host archives in the final host's output directory before building its archive. Upload all three archives and that manifest to one [GitHub release](https://github.com/wlkr-si/pour/releases).

Each archive contains `bin/pour`, `web/`, `recipes/`, `engine/capture.mjs`, `engine/clerk/` and the license. Omit `--core` to include the desktop app when a prebuilt window executable is available at `app/target/release/Pour` or the path set by `POUR_WINDOW_BIN`. Use a separate `--out` directory to keep both variants.

Archive order, timestamps, ownership and permissions are normalized so identical input files yield identical bytes. The installer chooses the archive for the current host from the manifest, verifies its SHA-256 and checks the layout before switching the active release. Set `POUR_RELEASE_URL` to a directory on an HTTPS mirror or to a loopback HTTP origin for a local installer check.
