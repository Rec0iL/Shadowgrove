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
- **Several pictures, names and texts:** put them together on one lamp, in five fonts or your own. Each one moves, sizes and turns on its own, and five blend modes say how they join.
- **Any shape:** square, diamond, round, or with 3, 5, 6 or 8 sides, and each of them as wide and as tall as you like. Flat sides print without supports and are glued together.
- **Wall, corner or ceiling:** a lamp folded into a corner throws the picture over both walls, and a table lamp shines it up to the ceiling.
- **Hidden picture:** folds the shade into facets, so that only the shadow shows the picture.
- **Only the picture glows:** let the shade close above the light, or fill everything round the picture with shadow.
- **The part behind the lamp:** printed into the cover in a second colour, as deep as you like, or as pieces to glue into pockets.
- **A clear tube for the light:** a piece of acrylic tube in your size takes the place of the printed arms, so nothing beside the light throws a stripe.
- **Follows your hand:** shadow, shade and cover picture move with the mouse; the exact parts follow within a second.
- **One base, many pictures:** magnets, if you want them, let you swap the shade.
- **On your own wall:** see the shadow at its real size on a photo of your wall. The photo stays on your device.
- **My lamps:** keep as many as you like in the browser.
- **It holds together:** loose pieces get bridges, heavy ones as many bars as their weight needs (you set how much they must hold, or switch the bars off), and lines too thin to print are widened.
- **How to build:** an animated guide puts your own lamp together step by step, wiring included, with a parts list and a sketch of everything to buy.
- **Files:** STL and 3MF, ready to print, with the same list and steps as text.
- **In your language:** English, German, Spanish, French, Italian, Dutch, Polish, Brazilian Portuguese, Japanese and Chinese. The flag at the top right switches.

The base takes one LED (5 mm, or a 1 W one on a 20 mm star board), a switch (a push button that
stays in or a small toggle switch, 4 to 22 mm, or a rectangular one that is pushed in) and either batteries (two AA, or three AAA or AA for the star) or USB-C (the usual socket boards and screw-on sockets, 12 to 30 mm wide).

> [!NOTE]
> Shadowgrove is new, and nobody has printed a whole lamp with it yet. Start with the test print
> (Print tab): it shows which hole sizes and line widths come out right on your printer.
> How much weight a bar can hold is worked out, not measured.

## Offline

Opened once, the page also works without a connection, and the browser can install it as an app.
It is one HTML file, so you can keep a copy too: right-click
[this link](https://rec0il.github.io/Shadowgrove/index.html), choose *Save link as*, and open the saved file.

## Build it yourself

Needs [Rust](https://rustup.rs) with the target `wasm32-unknown-unknown`, and Node 22 or newer. Runs in every browser since 2023.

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
- `tools/bench.mjs`: times the browser's engine on every kind of lamp

## Support

Shadowgrove is free. If you like it, you can [buy me a coffee on Ko-fi](https://ko-fi.com/rec0il).

## The Grove family

[Meshgrove](https://github.com/DonDavis-vibe/MeshGrove) looks after your 3D-print files,
[Bingrove](https://github.com/Rec0iL/Bingrove) makes Gridfinity inserts,
[Texgrove](https://github.com/Rec0iL/Texgrove) puts textures on models and
[Dicegrove](https://github.com/Rec0iL/Dicegrove) makes multi-colour dice.

## License

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), whichever you prefer.
