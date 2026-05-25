# landing-pod
A tiny web server that reads bookmarks from a [`nb`](https://github.com/xwmx/nb) notebook and serves an index. Built to be used from any device on your network.

![landing-pod filtered to the #clothing tag](docs/screenshot.png)

## What it does

`nb` stores bookmarks as a markdown file within a notebook. `landing-pod` walks the notebook, parses each `*.bookmark.md` for its title, URL, and tags; honors the notebook's `.pindex` for pin order; and serves a single HTML page with:

- A bookmark index. Pinned items appear first.
- A tag selector that filters via query string (`/?tag=foo`)
- Re-parsing on every request, so edits (or git commits) to the notebook show up on refresh.

## Quick start

```sh
cargo run --release -- <notebook> [port]
```

Port defaults to 3000. The notebook directory is resolved as `$NB_DIR/<notebook>`, or `~/.nb/<notebook>` if `$NB_DIR` is unset.

```sh
cargo run --release -- bookmarks 8080
open http://localhost:8080
```

## Deploying remotely

`landing-pod` is intentionally just "directory in, HTTP out." It doesn't pull, sync, or speak git. Pair it with whatever sync mechanism fits.

Possible patterns:

1. On the same host where you work with a copy of your notebook
2. Keep a checked out copy in sync (e.g., systemd timer)

## Architecture

| Path | Role |
| --- | --- |
| `src/lib.rs` + `src/nb.rs` | Parses nb's `.bookmark.md` format and `.pindex`. |
| `src/main.rs` | HTTP server (`tiny_http`) |
| `src/render.rs` | Server-side HTML generation via `maud`. |
| `assets/` | Static web assets. |

## License

MIT — see [LICENSE](LICENSE).
