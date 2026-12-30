# The accounting mark

![accounting brand sheet](contact-sheet.png)

A girdled crystal, shared with every application in the vecnode/vn suite. The lines
are vn-launcher's; the colour inside is finance's.

The suite keeps one mark and changes one thing per application: the **inlay**, the
colour that fills the facets. vn-launcher leaves it empty, vn-ranger fills it with
ember, accounting fills it with crimson. A new application gets the same crystal and a
new inlay; it does not get a new shape, a rotation, an outline variant or a different
gradient direction.

This file is the design record. [`MANIFEST.toml`](MANIFEST.toml) is the machine-readable
one: every palette value, every proportion, and the SHA-256 of every file in this
directory. [`README.md`](README.md) is the short guide.

## Construction

The mark lives on the same 24-unit grid as vn-launcher, so the two cannot drift apart:

- hexagon vertices: `(12,2.8) (20.8,7.4) (20.8,16.6) (12,21.2) (3.2,16.6) (3.2,7.4)`;
- crown ridge: `(3.2,7.4) → (12,12) → (20.8,7.4)`;
- spine: `(12,2.8) → (12,21.2)`;
- girdle: `(12,15.4) → (3.2,16.6)` and `(12,15.4) → (20.8,16.6)`;
- stroke: `2.914` units, round caps, round joins;
- facets: six, separated by the crown ridge, the girdle and the spine.

Every endpoint sits on a hexagon vertex or on the spine. That is what keeps the facets
meeting cleanly instead of crossing. The inlay is one hexagon fill beneath the linework,
so the ridges stay crisp and the facets read as one crystal rather than six coloured
tiles.

The inlay is a vertical gradient in two red ranges, with the ridge drawn in a second red
so the facets stay legible at small sizes:

- **light backgrounds** — `#F87171` at the crown, `#EF4444` at 55%, `#DC2626` at the
  base; ridge `#450A0A`;
- **dark backgrounds and the application tile** — `#B91C1C` at the crown, `#991B1B` at
  55%, `#7F1D1D` at the base; ridge `#FCA5A5`.

## The crimson

Red is the window's own accent, not a colour invented for a picture. It comes from the
suite's `CRIMSON` accent family: `theme::accent` is `#B91C1C` in the light theme and
`#F87171` in the dark theme. The mark and the interface use the same red family, so
changing one and not the other is a diff somebody sees.

| Token | Value | Use |
|---|---|---|
| Red highlight | `#F87171` | Top of the light-background gradient |
| Red bright | `#EF4444` | 55% stop of the light-background gradient |
| Red deep | `#DC2626` | Base of the light-background gradient |
| Crimson | `#B91C1C` | Top of the dark/app gradient; the light-theme accent |
| Crimson mid | `#991B1B` | 55% stop of the dark/app gradient |
| Crimson deep | `#7F1D1D` | Base of the dark/app gradient |
| Ridge on light | `#450A0A` | Linework on light backgrounds |
| Ridge on dark | `#FCA5A5` | Linework on dark backgrounds and the application tile |
| Ink | `#0B0D10` | The application tile |
| Muted | `#9AA1AC` | Secondary text on ink, never the mark |

The ridge is deliberately a different red in each range, never white: the old white
ridges flattened the facets on a dark tile, while a light-red or oxblood ridge keeps a
contrast step across the whole gradient.

## Contrast

Measured with the WCAG relative-luminance formula, on the pairs this asset set actually
uses:

| Pair | Ratio | Verdict |
|---|---:|---|
| Ridge on light `#450A0A` on red highlight `#F87171` | 5.84:1 | Non-text, clears 3:1 |
| Ridge on light on red bright `#EF4444` | 4.29:1 | Non-text, clears 3:1 |
| Ridge on light on red deep `#DC2626` | 3.34:1 | Non-text, clears 3:1 |
| Ridge on dark `#FCA5A5` on crimson `#B91C1C` | 3.41:1 | Non-text, clears 3:1 |
| Ridge on dark on crimson mid `#991B1B` | 4.38:1 | Non-text, clears 3:1 |
| Ridge on dark on crimson deep `#7F1D1D` | 5.28:1 | Non-text, clears 3:1 |
| Ridge on dark on ink `#0B0D10` | 10.25:1 | Non-text: the outline against the tile |
| White `#FFFFFF` on crimson `#B91C1C` | 6.47:1 | AA for normal text |
| White on red deep `#DC2626` | 4.83:1 | AA for normal text |

Every ridge stop clears 3:1 against the inlay it crosses, in the range each variant
uses. That is the reason for two red ranges: a single mid red would leave either the
light or the dark ridge below that floor. White text on crimson remains the text pair;
ink on crimson does not clear AA.

Colour is identity, not status. The mark stays crimson whether the quarter is settled or
late. Findings have their own semantic colours (`ok`, `warn`, `danger` in
`theme.rs`) and never recolour the mark.

## Clear space

Keep a margin of **6 units** on every side, one quarter of the mark's 24-unit height. At
1024 px that is 256 px; at 24 px it is 6 px. Nothing enters that margin: no text, no
badge, no border, no other mark.

The application tile's own ink square is the exception: the tile may touch the margin of
the surface it sits on, but the crystal inside it still keeps its clear space within the
tile.

In the window the mark is one square in the header, `theme::MARK` (26 points) from
`crates/ui/src/brand.rs`, followed by 9 points and the two lines of the title block. The
9 points are the clear space at that size, not a coincidence.

## Minimum sizes

| Asset | Digital | Print |
|---|---:|---:|
| Bare mark (`accounting.svg`, `accounting-white.svg`) | 32 px | 12 mm |
| Application tile (`accounting-app-*`) | 16 px | 6 mm |

Ranger's bare mark is allowed down to 24 px. This one starts at 32 px because of the
geometry: the thin bare strokes need more pixels to read cleanly. The application tile
adds the ink square as a solid silhouette and uses the higher-contrast light-red ridge,
so it is allowed down to 16 px.

## Which file to use

| Family | For |
|---|---|
| `accounting.svg`, `accounting-<size>.png` | Light backgrounds. Deep-red linework, red inlay, transparent elsewhere. |
| `accounting-white.svg`, `accounting-white-<size>.png` | Dark backgrounds. Light-red linework, crimson inlay, transparent elsewhere. |
| `accounting-app.svg`, `accounting-app-<size>.png` | An application icon: the mark on the suite's ink tile, with light-red ridges. |
| `accounting-app.rgba` | 64×64 unmultiplied RGBA of the tile, for packaging, a store listing or a shortcut. |
| `accounting-white.rgba` | 64×64 unmultiplied RGBA of the dark-background mark, for the tray icon. |

If a target takes raw bytes rather than a file, it gets one of the two `.rgba` files and
not a PNG decoder: both are 16,384 bytes, exactly the three fields `egui::IconData` takes.

Sizes are 16, 24, 32, 48, 64, 128, 256, 512 and 1024 pixels square. Every PNG was
rendered at its exact size from the SVG, not downscaled from a master. Prefer the SVG
wherever the target accepts it.

## The application icon

- Tile: 1024 × 1024, corner radius **308** (30.1%), fill `#0B0D10`.
- Crystal: the same 24-unit geometry, scaled **22.73×** and translated **239.25 px**,
  so the visible mark is about 468 × 486 px and sits at the optical centre.
- Ridges: `#FCA5A5`; inlay: `#B91C1C` at the crown, `#991B1B` at 55%, `#7F1D1D` at the base.
- The raw icon is 64 × 64 unmultiplied RGBA, 16,384 bytes.

The tile is ink, not crimson. An icon has to hold its own against whatever is behind it:
a bare red glyph sinks into a dark taskbar and a light-red one disappears on a light
one, whereas an ink tile with a light-red crystal and a crimson inlay reads on both.

**Where accounting itself uses which.** The application tile is the window icon
(`apps/accounting/src/main.rs`) and the mark in the header (`crates/ui/src/brand.rs`), from one
constant — `brand::TILE` — so the title bar and the window cannot disagree, and the
interface does not swap artwork when the theme changes. Nothing in this application uses
the bare mark: there is no tray icon yet, and a bare crimson crystal at the window's only
mark position would read as a bullet rather than as a logo.

## Using it

**Do**

- put the light mark on paper and the white mark on ink;
- use the application tile for a taskbar, a window, a store listing or a favicon;
- keep the clear space and the proportions;
- pair the mark with the name in text when the mark is small;
- use white on crimson for small labels and buttons.

**Do not**

- rotate, skew, stretch, crop, outline, bevel or add a shadow to the mark;
- recolour the inlay, or change its gradient direction;
- use the mark as a repeating pattern, a texture or a loading spinner;
- put the bare mark on a busy photograph or a low-contrast background;
- set ink text on crimson below 24 px;
- use the mark to imply an audit, a filing or an approval it did not perform;
- redraw the facets. The geometry is the suite identifier; a new application changes the
  inlay, not the crystal.

## Type

The wordmark is not part of this asset set yet. If one is added, use **Inter** (SIL Open
Font License 1.1), set the name in title case, and keep the same clear space around the
lockup. Do not draw a custom wordmark in the crystal's style: the crystal is the mark,
and the name is the name.

The window's header is the exception that proves it: it sets `accounting` in the
interface's own type at `theme::PAGE_TITLE`, because there it is a title, not a logo.

## Accessibility

- The mark is decorative when the name is beside it; give the image an empty `alt` in
  that case. When it stands alone, `alt="accounting"`.
- Colour is never the only signal. The inlay identifies the application; it does not
  report a state.
- The contrast pairs in the table above are the only ones approved for text.
- At small sizes, use the tile rather than a thin-stroked bare mark.

## Regenerating

The SVGs are the source of truth. To regenerate:

1. Render each SVG at the exact pixel size (a headless browser, `resvg`, or any SVG
   rasteriser) onto a transparent canvas.
2. For the application tile, keep the ink rounded square; only the corners are
   transparent.
3. Decode `accounting-app-64.png` to unmultiplied RGBA and write the 16,384 raw bytes to
   `accounting-app.rgba`; decode `accounting-white-64.png` the same way to
   `accounting-white.rgba`.
4. Regenerate `contact-sheet.png` from the rendered set.
5. Regenerate `MANIFEST.toml` so every digest matches the files that shipped.

A future `cargo xtask logo` will own steps 1–5, so the set is reproducible rather than
hand-maintained. Until then, the geometry above and the SVGs are enough to regenerate it
exactly.

## Licence

AGPL-3.0-only, like the rest of the repository — see [`../../LICENSE`](../../LICENSE).
The mark is original vecnode work and contains no third-party asset.
