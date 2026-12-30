//! The application's identity: the tile the window icon is built from, and the brand
//! the suite's kit draws with.
//!
//! The drawing is the kit's — the mark, the palette, the type scale and the chrome all
//! live in `vn_ui` and `vn-shell`. What stays here is the one thing no other application
//! can supply: [`TILE`], the 64 × 64 unmultiplied RGBA that `apps/accounting` hands to
//! `egui::IconData`, so the taskbar icon is the same picture on every launch and costs no
//! image decoder.

use vn_ui::theme::{Accent, Brand, Geometry, Mark};

/// The application's identity, as the suite's kit asks for it.
///
/// The accent is the suite's tested crimson — the accountant's family — and the geometry
/// is the suite's spacious window with this application's own minimum width, because the
/// invoices table was reviewed at 920 points and the rail is measured against that.
pub const BRAND: Brand = Brand {
    name: "accounting",
    // The top bar now carries the version beside the name; the suite's tagline is not
    // painted. The field stays empty so no other suite widget can bring it back.
    tagline: "",
    accent: Accent::CRIMSON,
    mark: Mark::CRIMSON,
    geometry: Geometry {
        window_min: [920.0, 740.0],
        ..Geometry::SPACIOUS
    },
};

/// The application tile: 64 × 64 unmultiplied RGBA, on the suite's ink.
pub const TILE: &[u8] = include_bytes!("../../../assets/logo/accounting-app.rgba");

/// Install the typefaces, the brand and the palette into a fresh context.
///
/// This is the sequence every `vn-*` window performs before its first frame: `set_fonts`
/// lands on the next pass, and the chrome sets its headings in the kit's semibold family
/// from frame zero.
pub fn install(ctx: &egui::Context, dark: bool) {
    vn_ui::fonts::install(ctx);
    vn_ui::theme::install(ctx, BRAND);
    vn_ui::theme::apply(ctx, dark);
}
