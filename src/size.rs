//! Output size presets from the diagram-design output spec: a fixed canvas for a document, a slide, a social
//! card or a printed page, and the type scale that keeps the diagram readable there.

use serde::{Deserialize, Serialize};

const STANDARD: f64 = 1.0;
const PRESENTATION: f64 = 16.0 / 12.0;
const SOCIAL_SAFE_AREA: f64 = 24.0;

/// The canvas of the output. `Fit` sizes the canvas to the diagram; every other preset is a fixed canvas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum Size {
    #[default]
    #[serde(rename = "fit")]
    Fit,
    #[serde(rename = "doc-inline")]
    DocInline,
    #[serde(rename = "doc-wide")]
    DocWide,
    #[serde(rename = "slide-16x9")]
    Slide16x9,
    #[serde(rename = "slide-4x3")]
    Slide4x3,
    #[serde(rename = "social-og")]
    SocialOg,
    #[serde(rename = "social-square")]
    SocialSquare,
    #[serde(rename = "print-a4-landscape")]
    PrintA4Landscape,
}

/// Where a diagram of a given size sits on a fixed canvas: scaled by `scale`, then moved by `x` and `y`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Framing {
    pub width: f64,
    pub height: f64,
    pub scale: f64,
    pub x: f64,
    pub y: f64,
}

impl Size {
    /// The preset with this name, as `--size` and `--params` spell it.
    pub fn named(name: &str) -> Option<Size> {
        serde_json::from_value(serde_json::Value::String(name.to_string())).ok()
    }

    /// The canvas width and height; None for `Fit`.
    pub fn canvas(self) -> Option<(f64, f64)> {
        match self {
            Size::Fit => None,
            Size::DocInline => Some((960.0, 600.0)),
            Size::DocWide | Size::Slide16x9 => Some((1280.0, 720.0)),
            Size::Slide4x3 => Some((1024.0, 768.0)),
            Size::SocialOg => Some((1200.0, 632.0)),
            Size::SocialSquare => Some((1080.0, 1080.0)),
            Size::PrintA4Landscape => Some((1120.0, 792.0)),
        }
    }

    /// How much larger than the standard type ramp the preset draws: 16 px node names on slides and social
    /// cards, 12 px elsewhere.
    pub fn type_scale(self) -> f64 {
        match self {
            Size::Slide16x9 | Size::Slide4x3 | Size::SocialOg | Size::SocialSquare => PRESENTATION,
            Size::Fit | Size::DocInline | Size::DocWide | Size::PrintA4Landscape => STANDARD,
        }
    }

    fn safe_area(self) -> f64 {
        if self == Size::SocialOg {
            SOCIAL_SAFE_AREA
        } else {
            0.0
        }
    }

    /// The diagram of `width` by `height` centred on the canvas, at the preset's type scale or smaller when it
    /// does not fit; None for `Fit`.
    pub fn framing(self, width: f64, height: f64) -> Option<Framing> {
        let (canvas_width, canvas_height) = self.canvas()?;
        let room = 2.0 * self.safe_area();
        let scale = self.type_scale().min((canvas_width - room) / width).min((canvas_height - room) / height);
        let x = (canvas_width - width * scale) / 2.0;
        let y = (canvas_height - height * scale) / 2.0;
        Some(Framing { width: canvas_width, height: canvas_height, scale, x, y })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PRESETS: [(&str, Size); 8] = [
        ("fit", Size::Fit),
        ("doc-inline", Size::DocInline),
        ("doc-wide", Size::DocWide),
        ("slide-16x9", Size::Slide16x9),
        ("slide-4x3", Size::Slide4x3),
        ("social-og", Size::SocialOg),
        ("social-square", Size::SocialSquare),
        ("print-a4-landscape", Size::PrintA4Landscape),
    ];

    #[test]
    fn every_preset_has_its_spec_name() {
        for (name, size) in PRESETS {
            assert_eq!(Size::named(name), Some(size));
        }
        assert_eq!(Size::named("poster"), None);
    }

    #[test]
    fn every_canvas_is_on_the_four_pixel_grid() {
        for (name, size) in PRESETS {
            if let Some((width, height)) = size.canvas() {
                assert!(width % 4.0 == 0.0 && height % 4.0 == 0.0, "{name}");
            }
        }
    }

    #[test]
    fn a_small_diagram_on_a_slide_is_drawn_at_the_presentation_type_size_and_centred() {
        let framing = Size::Slide16x9.framing(480.0, 240.0).expect("a fixed canvas");
        assert_eq!(framing.scale, PRESENTATION);
        assert_eq!(framing.x, (1280.0 - 640.0) / 2.0);
        assert_eq!(framing.y, (720.0 - 320.0) / 2.0);
    }

    #[test]
    fn a_small_diagram_in_a_document_keeps_the_standard_type_size() {
        assert_eq!(Size::DocInline.framing(480.0, 240.0).map(|framing| framing.scale), Some(STANDARD));
    }

    #[test]
    fn a_large_diagram_shrinks_to_fit_the_canvas() {
        let framing = Size::DocInline.framing(1920.0, 600.0).expect("a fixed canvas");
        assert_eq!(framing.scale, 0.5);
        assert_eq!((framing.x, framing.y), (0.0, 150.0));
    }

    #[test]
    fn a_social_card_keeps_its_safe_area_clear() {
        let framing = Size::SocialOg.framing(2400.0, 400.0).expect("a fixed canvas");
        assert_eq!(framing.x, SOCIAL_SAFE_AREA);
    }

    #[test]
    fn fit_keeps_the_diagram_size() {
        assert_eq!(Size::Fit.framing(480.0, 240.0), None);
    }
}
