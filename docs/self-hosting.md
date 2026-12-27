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
pour serve --port 4190
```

On a Linux host with systemd and Caddy, run the following commands from a Pour source checkout matching the installed release. Copy your library to the host first if it lives elsewhere. For the first install, seed systemd's state directory from that library.

```sh
sudo install -m 0755 "$HOME/.local/bin/pour" /usr/local/bin/pour
sudo install -d -m 0755 /usr/local/share/pour
sudo cp -R "$HOME/.local/pour/current/web" /usr/local/share/pour/
sudo install -d -m 0700 /var/lib/private /var/lib/private/pour-node
sudo cp -R "${POUR_HOME:-$HOME/.pour}/." /var/lib/private/pour-node/
sudo install -m 0644 deploy/systemd/pour-node.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now pour-node
```

Add the creator block from [the Caddyfile](../deploy/Caddyfile) to your Caddy configuration and replace `node.example.com` with your hostname. Point its DNS at the server and allow inbound TCP 80 and 443 for Caddy. Reload Caddy. Pour listens on loopback, and Caddy handles HTTPS and immutable media caching.

```sh
sudo caddy validate --config /etc/caddy/Caddyfile --adapter caddyfile
sudo systemctl reload caddy
curl -fsS https://node.example.com/.well-known/pour.json
journalctl -u pour-node -n 30
```

## 2. Deploy a static node

Run `pour export --static public` with an empty output directory. Deploy its contents at the root of a site and keep `.well-known/pour.json`. The site's HTTPS origin must match the library's `--node-url`.

**GitHub Pages.** Start with a public repository for the free plan. Put a separate, public-only Pour library in `library/` so the repository itself contains only material you intend to share. Copy [the workflow](../deploy/github-pages/pour-publish.yml) to `.github/workflows/pour-publish.yml`. In **Settings → Pages**, set the source to **GitHub Actions**. Use a user or organization root site or configure a custom domain. A project site served under a repository subpath cannot serve Pour's root-relative URLs. Run **Publish Pour node** from **Actions**. Set the optional repository variable `POUR_VERSION` to pin the CLI release.

**Cloudflare Pages.** Create a Pages Direct Upload project and deploy the export with `npx wrangler pages deploy public --project-name pour-library`. Keep the generated `_headers` file so Pages applies the media headers.

After either deployment, fetch the public manifest and open a board. Re-export and redeploy to publish updates.

```sh
curl -fsS https://node.example.com/.well-known/pour.json
pour follow https://node.example.com
```

## 3. Run the handle registry

The registry resolves handles and indexes verified creator nodes. Keep its state separate from creator libraries. Use a production Clerk instance for the registry origin and enable your preferred sign-in providers.

Install `pour` and its `web/` assets as above. With Node.js 22 or newer available on the system PATH, install the Clerk adapter from the matching source checkout and the registry service.

```sh
sudo install -d -m 0755 /usr/local/share/pour/clerk
sudo install -m 0644 engine/clerk/verify.mjs engine/clerk/package.json engine/clerk/package-lock.json /usr/local/share/pour/clerk/
sudo npm --prefix /usr/local/share/pour/clerk ci --omit=dev --ignore-scripts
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

To register a creator node, claim its handle on the registry, then set the issued token in the creator library and publish the updated manifest.

```sh
pour init --handle gallery --node-url https://node.example.com --claim-token REPLACE_ME
```

For a static node, export and deploy again. For a systemd node, update the service's state library. Submit the node URL for verification in the registry.

## Release assets

Publish `pour-macos-arm64.tar.gz`, `pour-linux-x86_64.tar.gz` and `pour-linux-arm64.tar.gz` on the same [GitHub release](https://github.com/wlkr-si/pour/releases), with a `SHA256SUMS.txt` generated from those exact archives. Each archive has `bin/pour` and `web/` at its root. Package Linux from the contents of `build/Pour/`. For the macOS CLI archive, use the signed helper from `build/Pour.app/Contents/Helpers/pour` as `bin/pour`, with `Contents/Resources/web` as `web/`. Distribute the desktop app separately.
