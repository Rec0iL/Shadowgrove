<p align="center"><img src="branding/banner.jpg" alt="Shadowgrove" width="100%"></p>

# Shadowgrove

**Turn any picture into a lamp that throws it on your wall as a shadow.** Shadowgrove works out
the shade, shows the real shadow in 3D and gives you the files for your 3D printer.

### [Open Shadowgrove in your browser](https://rec0il.github.io/Shadowgrove/)

Nothing to install, no account. Your pictures stay on your computer.

[![Support me on Ko-fi](https://img.shields.io/badge/Ko--fi-support%20me-4ccaa2?logo=kofi&logoColor=white)](https://ko-fi.com/rec0il)

![Shadowgrove with a tree of life: settings on the left, the lamp and its shadow on the wall](branding/screenshot.jpg)

## What it does

- **Your picture or a drawn one:** SVG, PNG or JPG, or one of eight patterns that come out different every time.
- **Place it on the wall:** drag, size and turn the shadow right in the 3D view.
- **Any shape:** square, round, or with 3, 5, 6 or 8 sides. Flat sides print without supports and are glued together.
- **Wall, corner or ceiling:** the picture can run round a corner, or shine upwards from a table lamp.
- **Hidden picture:** folds the shade into facets, so that only the shadow shows the picture.
- **One base, many pictures:** magnets let you swap the shade.
- **It holds together:** loose pieces get bridges, and lines too thin to print are widened.
- **Everything you need to build it:** STL and 3MF files, a shopping list, wiring and assembly steps.

The base takes one LED, a push button that stays in (12, 16, 19 or 22 mm) and either two AA
batteries or USB-C.

> [!NOTE]
> Shadowgrove is new, and nobody has printed a whole lamp with it yet. Start with the test print
> (Print tab): it shows which hole sizes and line widths come out right on your printer.

## Offline

The whole app is one HTML file that works without a connection. Right-click
[this link](https://rec0il.github.io/Shadowgrove/index.html), choose *Save link as*, and open the saved file.

## Build it yourself

Needs [Rust](https://rustup.rs) with the target `wasm32-unknown-unknown`, and Node 22 or newer.

```bash
npm --prefix app install
npm --prefix app run engine   # Rust engine for the browser, quick build
npm --prefix app run dev      # http://localhost:5183
npm --prefix app run build    # app/dist/index.html
cargo test --release          # follows the light through the finished parts
```

- `crates/shadowgrove-core`: all geometry (picture, shade, base, export)
- `crates/shadowgrove-web`: the engine's plain C interface for the browser
- `app`: Svelte and three.js; the shadow you see is drawn from the printable parts themselves
- `tools/make_logo.py`: draws the icon and the banner

## Support

Shadowgrove is free. If you like it, you can [buy me a coffee on Ko-fi](https://ko-fi.com/rec0il).

## The Grove family

[Meshgrove](https://github.com/DonDavis-vibe/MeshGrove) looks after your 3D-print files,
[Bingrove](https://github.com/Rec0iL/Bingrove) makes Gridfinity inserts,
[Texgrove](https://github.com/Rec0iL/Texgrove) puts textures on models and
[Dicegrove](https://github.com/Rec0iL/Dicegrove) makes multi-colour dice.

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), whichever you prefer.
