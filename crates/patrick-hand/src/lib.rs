//! The Patrick Hand typeface, embedded.
//!
//! The bundled variants ship as [`EmbeddedFont`] entries,
//! feature-gated per variant so a binary only carries the weights
//! it declares - plus `all` for the whole set [`PATRICK_HAND`].
//! The font is OFL-licensed (`assets/FONT-LICENSE.txt`), upstream
//! at <https://fonts.google.com/specimen/Patrick+Hand>.

pub use smearor_commons_font::EmbeddedFont;
pub use smearor_commons_font::EmbeddedFonts;

/// `PatrickHand-Regular.ttf`.
#[cfg(feature = "regular")]
pub const PATRICK_HAND_REGULAR: EmbeddedFont = EmbeddedFont {
    name: "PatrickHand-Regular.ttf",
    bytes: include_bytes!("../assets/PatrickHand-Regular.ttf"),
};

/// The bundled Patrick Hand set.
#[cfg(feature = "all")]
pub const PATRICK_HAND: EmbeddedFonts = EmbeddedFonts::new(&[PATRICK_HAND_REGULAR]);
