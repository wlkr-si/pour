# Mac updater

`pour-update` checks the public [WLKR.SI feed](https://wlkr.si/release/pour/desktop/stable.json), verifies a signed release and exchanges the whole `Pour.app`. The Rune window and `pour update` start it when needed. Nothing stays resident after an update.

| Path | Contents |
| --- | --- |
| [`tool/`](tool/) | Pour’s host: installation method, saved receipts, idle checks, restart and recovery. |
| [`host/`](host/) | The studio’s release identities, guarded feed check and shared wording. |
| [`vendor/release/`](vendor/release/) | Hex’s Release v1 library. See [its source and notices](vendor/release/ORIGIN.md). |

`host/` and `vendor/release/` are unmodified copies from WLKR.SI Release v0.0.1. This workspace uses Blood 0.0.26. The rest of Pour uses 0.0.21.

```sh
cd update
blood check
blood lint
blood build pour.update.main --opt 2 -o ../build/pour-update
```

## How an update runs

1. The helper reads the feed, refuses a lower sequence or version and remembers the receipt.
2. **Update** downloads the ZIP, checks its size and SHA-256, unpacks it beside the app and requires a notarized Developer ID signature for `si.wlkr.pour` from the studio’s team.
3. **Restart Pour** waits for the window, the library lock and other Pour commands. Open drafts and transfers hold it back. The helper then exchanges the two app folders in one step.
4. The window closes, the earlier local service finishes its current request and stops, and the new version opens. When it answers with the expected version, the helper removes the earlier copy.
5. If the new version doesn’t answer within 45 seconds, the helper puts the earlier copy back and opens it. If it can’t, it keeps both and reports the path.

Closing the window before a restart discards the download. MCP servers and nodes that were already running keep the earlier version until you restart them.

To rehearse, copy a notarized direct build into a scratch folder, set `POUR_HOME` to a disposable library and `POUR_UPDATE_URL` to a loopback feed. The app in Applications stays untouched.
