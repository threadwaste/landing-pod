# landing-pod

A Rust binary that reads bookmarks from a [`nb`](https://github.com/xwmx/nb) notebook directory and serves a single-page HTML index over HTTP. Designed to live on a homelab and be reached over Tailscale.

## Build & test

- `cargo build` — debug build
- `cargo test` — runs unit tests in `nb` (parser) and `main` (query-string handling)
- `cargo run -- <notebook> [port]` — port defaults to 3000

## Layout

| Path | Role |
| --- | --- |
| `src/lib.rs` | Crate root. Declares `pub mod nb;` |
| `src/nb.rs` | nb file-format parser. Exposes `Bookmark` and `collect_from_dir(&Path)`. **Pure: no env, no I/O outside the supplied path.** |
| `src/main.rs` | Binary: CLI parsing, env resolution, HTTP server, request loop, query-string handling |
| `src/render.rs` | Maud template + presentation helpers (`host`, `format_tag_list`, `unique_sorted_tags`, `tag_link`). Bound to the binary via `mod render;`, not part of the lib. |
| `assets/style.css` | Embedded into the binary via `include_str!("../assets/style.css")` |

## Conventions established in this codebase

- **Library purity.** Anything in `landing_pod::nb` takes inputs from arguments only. `$NB_DIR` / `$HOME` / CLI args / `process::exit` belong in `main.rs`. If you find yourself reaching for `std::env` inside `nb.rs`, the function belongs somewhere else.
- **Templates stay in the binary.** `render.rs` is binary-internal (declared `mod render;` in `main.rs`). Future consumers of `landing_pod::nb` shouldn't import our maud template as a side effect.
- **Maud auto-escapes.** Don't add manual HTML-escaping helpers. For content that must stay raw (the `<style>` body, anything pre-rendered), wrap with `PreEscaped(...)`.
- **CSS lives at `assets/style.css`.** Loaded via `include_str!` so the binary stays single-file. Don't inline CSS as a string literal.
- **Drop dead code.** Helpers earn their place. `url_encode` / `url_decode` were removed once tag values were proven URL-safe; revisit if the tag character set widens beyond what `form_urlencoded` round-trips correctly without help.
- **Tests next to code** via `#[cfg(test)] mod tests`. Parser tests in `nb.rs`, query-string tests in `main.rs`.

## nb on-disk format (relevant subset)

- Each bookmark is a `*.bookmark.md` file under `~/.nb/<notebook>/`.
- First `# Heading` line = title. URL = first `<https://...>` token.
- Tags live in a `## Tags` section as space-separated `#tag` tokens. Section ends at the next `## ` or `# ` heading. Tag chars are alphanumeric (Unicode-aware) + `-` + `_`.
- Pins live in `<notebook>/.pindex` — newline-delimited bare filenames, slot 0 = first pin. Matched against bookmark filenames (basename only, not relative path); subfolder-nested bookmarks are not currently matched.

## Aesthetic

Engineering-datasheet vibe: cream paper (`#ece8de`), monospace font stack, oxblood accent (`#8c2522`) reserved for active tag and pin markers, `§n.n` section codes, `FIG. NN` callouts, `[x]`/`[ ]` for tag toggles, `*` suffix in № column for pinned rows with a `* PINNED` footnote-style legend below the table when applicable. ASCII only — no emoji, no icons.

## Deployment intent

Run on a homelab, point at a synced nb notebook (systemd timer pulling a git remote, a Syncthing share, `nb sync` on the box, etc.), reach over Tailscale. `landing-pod` itself does not pull or sync — it's "directory in, HTTP out" by design.
