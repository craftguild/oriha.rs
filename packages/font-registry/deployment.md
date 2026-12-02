# VPS deployment

The checkout is `/opt/progressiveworks-co/font-registry` on `s0.progressiveworks.co`.
The service runs from `packages/font-registry` as user `rocky`, managed by the existing pm9 daemon.
Cloudflare Tunnel forwards `font-registry.progressiveworks.co` to `http://127.0.0.1:8086`.

## Prepare

Use Node.js 24.11 or later and the fixed Craftguild engine for the canonical build.
The source repository is https://github.com/craftguild/oriha.rs.
Build and verify the Node artifact with `make build-font-registry` and `make acceptance-font-registry` before deployment.
The artifact bundles its runtime JavaScript and contains the verified fonts, source evidence and licenses in `dist/generated`.
It needs no runtime environment secrets, database, Google Fonts connection, GitHub connection or `node_modules`.
A qualified artifact can be copied to the VPS and its HTTP/byte acceptance repeated there without installing build dependencies; character-map checks run on the build host.
Retain `generated` and its provenance or a verified artifact backup for later rebuilds; font assets are intentionally excluded from Git.

## Start

```sh
ssh -o BatchMode=yes s0.progressiveworks.co
cd /opt/progressiveworks-co/font-registry/packages/font-registry
pm9 start-or-restart pm9.toml --only font-registry
curl --fail http://127.0.0.1:8086/index.json
pm9 save
```

`pm9.toml` sets `HOST=127.0.0.1`, `PORT=8086` and `FONT_REGISTRY_ROOT=dist/generated`.
The enabled shared pm9 system service restores saved applications after reboot.
Do not reinstall or restart the shared manager for this application.

```sh
pm9 list
pm9 logs font-registry --lines 30
pm9 restart font-registry
pm9 stop font-registry
```

## Cloudflare

Preserve all existing ingress entries in `/etc/cloudflared/config.yml` and insert this before the final catch-all:

```yaml
  - hostname: font-registry.progressiveworks.co
    service: http://127.0.0.1:8086
```

Back up the configuration, validate the candidate and then restart only cloudflared.
Verify its active state and successful tunnel registrations.
DNS uses a proxied CNAME from `font-registry.progressiveworks.co` to `bacafe10-4526-4227-9843-21fb474fbb02.cfargotunnel.com`.
The domain owner manages DNS separately.

## Verify and update

Check HTTPS, catalog JSON, CSS assets, public CORS/cache headers and font/license hashes after deployment.
The Node acceptance suite validates the copied deployment on an owned loopback port, checks all installed font hashes, exercises font/license routes and rejects traversal.
It also checks advertised CJK/Latin glyph coverage and regional monospace widths.

For later updates, build in a sibling release directory, retain the previous `dist`, stop only `font-registry`, replace its artifact, and start it with `pm9.toml`.
If the health check fails, restore the prior artifact and start it again.
Keep application logs on the VPS through pm9; the application does not log caller IPs or document content.

The markup client points directly to `https://font-registry.progressiveworks.co/index.json`.
Old Vercel URLs, removed families and old catalog assets are not part of the compatibility contract.
Expo update delivery is a separate client operation performed only after the new HTTPS endpoint has been verified.
