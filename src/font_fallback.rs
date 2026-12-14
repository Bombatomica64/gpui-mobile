//! Keeps a missing font from crashing the app.
//!
//! GPUI panics when a requested family is missing and nothing in its fallback stack
//! is installed either. That stack names desktop fonts, so on Android any missing
//! family is fatal, and GPUI Kit asks for some while it starts.

use std::{borrow::Cow, sync::Arc};

use anyhow::Result;
use gpui::{
    Bounds, DevicePixels, Font, FontId, FontMetrics, FontRun, GlyphId, Hsla, LineLayout,
    MissingGlyphSink, Pixels, PlatformTextSystem, RenderGlyphParams, Size, TextRenderingMode,
};

/// A family in GPUI's fallback stack, used here as the way to the system font.
const FALLBACK_FAMILY: &str = ".ZedSans";
const SYSTEM_FAMILY: &str = ".SystemUIFont";

/// A text system whose fallback stack always ends at the platform's system font.
pub struct SystemFontFallback<T>(pub Arc<T>);

impl<T: PlatformTextSystem> PlatformTextSystem for SystemFontFallback<T> {
    fn font_id(&self, font: &Font) -> Result<FontId> {
        self.0.font_id(font).or_else(|error| {
            if font.family != FALLBACK_FAMILY {
                return Err(error);
            }
            let mut system = font.clone();
            system.family = SYSTEM_FAMILY.into();
            self.0.font_id(&system)
        })
    }

    fn add_fonts(&self, fonts: Vec<Cow<'static, [u8]>>) -> Result<()> {
        self.0.add_fonts(fonts)
    }

    fn set_missing_glyph_sink(&self, sink: Option<Arc<dyn MissingGlyphSink>>) {
        self.0.set_missing_glyph_sink(sink)
    }

    fn all_font_names(&self) -> Vec<String> {
        self.0.all_font_names()
    }

    fn prewarm_fonts(&self, font_ids: &[FontId]) {
        self.0.prewarm_fonts(font_ids)
    }

    fn font_metrics(&self, font_id: FontId) -> FontMetrics {
        self.0.font_metrics(font_id)
    }

    fn typographic_bounds(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Bounds<f32>> {
        self.0.typographic_bounds(font_id, glyph_id)
    }

    fn advance(&self, font_id: FontId, glyph_id: GlyphId) -> Result<Size<f32>> {
        self.0.advance(font_id, glyph_id)
    }

    fn glyph_for_char(&self, font_id: FontId, ch: char) -> Option<GlyphId> {
        self.0.glyph_for_char(font_id, ch)
    }

    fn glyph_raster_bounds(&self, params: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
        self.0.glyph_raster_bounds(params)
    }

    fn rasterize_glyph(
        &self,
        params: &RenderGlyphParams,
        raster_bounds: Bounds<DevicePixels>,
    ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
        self.0.rasterize_glyph(params, raster_bounds)
    }

    fn layout_line(&self, text: &str, font_size: Pixels, runs: &[FontRun]) -> LineLayout {
        self.0.layout_line(text, font_size, runs)
    }

    fn recommended_rendering_mode(&self, font_id: FontId, font_size: Pixels) -> TextRenderingMode {
        self.0.recommended_rendering_mode(font_id, font_size)
    }

    fn glyph_dilation_for_color(&self, color: Hsla) -> u8 {
        self.0.glyph_dilation_for_color(color)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A phone's fonts: the system one, and none that GPUI falls back to.
    struct Phone;

    const ROBOTO: FontId = FontId(7);

    impl PlatformTextSystem for Phone {
        fn font_id(&self, font: &Font) -> Result<FontId> {
            match font.family.as_ref() {
                SYSTEM_FAMILY | "Roboto" => Ok(ROBOTO),
                family => anyhow::bail!("{family} is not installed"),
            }
        }
        fn add_fonts(&self, _: Vec<Cow<'static, [u8]>>) -> Result<()> {
            Ok(())
        }
        fn all_font_names(&self) -> Vec<String> {
            vec!["Roboto".into()]
        }
        fn font_metrics(&self, _: FontId) -> FontMetrics {
            unimplemented!()
        }
        fn typographic_bounds(&self, _: FontId, _: GlyphId) -> Result<Bounds<f32>> {
            unimplemented!()
        }
        fn advance(&self, _: FontId, _: GlyphId) -> Result<Size<f32>> {
            unimplemented!()
        }
        fn glyph_for_char(&self, _: FontId, _: char) -> Option<GlyphId> {
            unimplemented!()
        }
        fn glyph_raster_bounds(&self, _: &RenderGlyphParams) -> Result<Bounds<DevicePixels>> {
            unimplemented!()
        }
        fn rasterize_glyph(
            &self,
            _: &RenderGlyphParams,
            _: Bounds<DevicePixels>,
        ) -> Result<(Size<DevicePixels>, Vec<u8>)> {
            unimplemented!()
        }
        fn layout_line(&self, _: &str, _: Pixels, _: &[FontRun]) -> LineLayout {
            unimplemented!()
        }
        fn recommended_rendering_mode(&self, _: FontId, _: Pixels) -> TextRenderingMode {
            unimplemented!()
        }
    }

    #[test]
    fn a_missing_family_resolves_to_the_system_font() {
        let text_system = gpui::TextSystem::new(Arc::new(SystemFontFallback(Arc::new(Phone))));
        let missing = gpui::font("DejaVu Sans Mono");
        assert_eq!(text_system.resolve_font(&missing), ROBOTO);
        assert_eq!(text_system.resolve_font(&missing.bold()), ROBOTO);
    }

    #[test]
    fn other_missing_families_stay_missing() {
        assert!(
            SystemFontFallback(Arc::new(Phone))
                .font_id(&gpui::font("Lilex"))
                .is_err()
        );
    }
}
