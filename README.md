# ascii-qr

A Rust CLI that prints QR codes to your terminal using half-block characters. Paste a URL, scan with your phone, no PNG round-trip.

```text
$ ascii-qr "https://sen.ltd/portfolio/"
  █▀▀▀▀▀█ ▀█▄▄▄▄█   █▀▀▀▀▀█
  █ ███ █ ▀██▄▄█▄▀█ █ ███ █
  █ ▀▀▀ █ ▄▄█ ▀█  ▄ █ ▀▀▀ █
  ▀▀▀▀▀▀▀ ▀▄▀▄█ ▀▄█ ▀▀▀▀▀▀▀
  ▀▄█  ▄▀▀ █▀▀█ ▄▄▀ ▄█ ▄▀▄█
  ▄█ ▀▄▀▀▄█ ▀█▄▀ ▀█▄▀  █▀ ▀
   █ ▀▀▄▀  █ ▀▀  ██ █▄   ▄█
  ▀▀█▄▄▀▀▄▀▀ █▄  ▀█ ▄▄▄█▀ ▀
  ▀▀▀▀  ▀▀▄█▀▄▀▄ ██▀▀▀█  ▀▄
  █▀▀▀▀▀█ ▀▀ █▄ ▄▄█ ▀ █   █
  █ ███ █   ▄▄█▄ ▀▀▀▀▀█ ▄█
  █ ▀▀▀ █ ▀ █▀ ▀  ▄█▄██▀ ▀▀
  ▀▀▀▀▀▀▀ ▀   ▀   ▀▀   ▀  ▀
```

## Why

Two scenarios where this beats a PNG:

- **"open this URL on my phone"** — typing a long URL is a pain, copy-paste-from-screen-to-phone is awkward, and emailing yourself feels heavy. A terminal QR is one command and you scan it from across the desk.
- **CI / SSH boxes** — no GUI, no clipboard, but you need to surface a one-time token URL or a deploy preview. Print and read.

## Build & run

```sh
# Native
cargo install --path .
ascii-qr "https://example.com"

# Docker
docker build -t ascii-qr .
docker run --rm ascii-qr "https://example.com"

# Stdin (chain it)
echo "https://example.com" | ascii-qr
```

## CLI

```text
USAGE:
    ascii-qr [OPTIONS] [TEXT]

ARGS:
    [TEXT]   Text to encode. Reads from stdin if omitted.

OPTIONS:
    --ec <LEVEL>      Error correction level: l (7%), m (15%), q (25%), h (30%).
                      Default: m.
    --border <N>      Quiet-zone size in modules. Default: 2.
    --invert          Swap dark and light cells. Use on a light terminal.
```

## How it works

Each line of output represents **two vertically-stacked QR modules**, packed into a single character row:

| Top module | Bottom module | Character |
|---|---|---|
| dark  | dark  | `█` (`U+2588` full block) |
| dark  | light | `▀` (`U+2580` upper half) |
| light | dark  | `▄` (`U+2584` lower half) |
| light | light | space |

A typical terminal cell is ≈2:1 tall:wide, so packing two QR modules per character row makes the rendered code roughly square — phone scanners read it cleanly without zooming.

## Tests

```sh
cargo test --release
```

16 tests:

- 9 unit tests in `src/render.rs`: empty grid → empty string, all-light → blank lines, single dark module → upper-half block, full-dark grid → full blocks, inverted theme swaps the rendering, the quiet-zone border adds the right number of modules on every side, and a 2×2 checkerboard renders to the expected `▀▄`.
- 2 unit tests in `src/main.rs`: the EC level parser accepts short and long forms (`l`, `low`, `m`, `medium`, etc.) and rejects garbage.
- 7 integration tests via `assert_cmd` exercising the binary: empty input → exit 2 with a clear message; positional arg and stdin both produce block output; an invalid `--ec` level → exit 2; `--ec h` produces a not-smaller QR than `--ec l`; `--invert` flips the block population; `--border` changes the line count.

The pure rendering function in `src/render.rs` takes a closure for the dark-module lookup, so it's exercised in tests with synthetic grids — no need to go through `qrcode` for the unit tests, which keeps them fast and the failure messages surgical.

## License

MIT

<!-- sen-publish:links -->
## Links

- 📝 記事: https://qiita.com/sen-ltd/items/d1d7536a7c3ec194d9d4
- 📝 dev.to: https://dev.to/sendotltd/a-150-line-rust-cli-that-renders-qr-codes-in-your-terminal-half-block-characters-pack-two-modules-1jei
<!-- /sen-publish:links -->
