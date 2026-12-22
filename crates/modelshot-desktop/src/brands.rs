//! A sign for every source of answers, drawn from what ships in this binary.
//!
//! The logos of the providers stay out. Of their published terms, read in
//! December 2026, none clearly allows a third party to show the logo as a
//! label, and most ask for permission first (see ADR 040). Until one is given,
//! a provider is known by the initials of its name in the typeface of the
//! application, always beside the name itself.
//!
//! The sign names the endpoint that receives the prompts. A model routed by
//! OpenRouter carries the sign of OpenRouter, whoever made the model.
use crate::icons::{self, Icon};
use crate::style::*;
use eframe::egui::{
    Color32, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};
use modelshot_core::study::Provider;
use modelshot_lang::same;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Icon(Icon),
    /// Two letters, written the way the provider writes its name.
    Initials(&'static str),
}

impl From<Icon> for Mark {
    fn from(icon: Icon) -> Self {
        Self::Icon(icon)
    }
}

impl From<Provider> for Mark {
    fn from(provider: Provider) -> Self {
        match provider {
            Provider::Anthropic => Self::Initials(same!("An")),
            Provider::Openai => Self::Initials(same!("OA")),
            Provider::Gemini => Self::Initials(same!("Ge")),
            Provider::Openrouter => Self::Initials(same!("OR")),
            Provider::Ollama => Self::Initials(same!("Ol")),
            Provider::Compatible => Self::Icon(Icon::Computer),
            Provider::Mock => Self::Icon(Icon::Simulation),
            Provider::Manual => Self::Icon(Icon::Sheet),
        }
    }
}

impl Mark {
    /// The sign for a provider as a snapshot records it. A name this version
    /// does not know gets the neutral sheet.
    pub fn recorded(name: &str) -> Self {
        [
            Provider::Anthropic,
            Provider::Openai,
            Provider::Gemini,
            Provider::Openrouter,
            Provider::Ollama,
            Provider::Compatible,
            Provider::Mock,
        ]
        .into_iter()
        .find(|provider| provider.name() == name)
        .map_or(Self::Icon(Icon::Sheet), Self::from)
    }

    /// Paint the sign as an icon of 16 points, centered on a point.
    pub fn paint_at(self, painter: &Painter, center: Pos2, color: Color32) {
        match self {
            Self::Icon(icon) => icons::paint_at(painter, center, 16., icon, color),
            Self::Initials(text) => {
                let frame = Rect::from_center_size(center, vec2(20., 17.));
                let line = Stroke::new(1.0_f32, color.gamma_multiply(0.55));
                painter.rect_stroke(frame, 4, line, StrokeKind::Inside);
                self.letters(painter, center, size::TINY, text, color);
            }
        }
    }

    /// The same sign, larger and without its frame, inside a badge.
    pub fn paint_in_badge(self, painter: &Painter, center: Pos2, color: Color32) {
        match self {
            Self::Icon(icon) => icons::paint_at(painter, center, 17., icon, color),
            Self::Initials(text) => self.letters(painter, center, size::BODY, text, color),
        }
    }

    fn letters(self, painter: &Painter, center: Pos2, size: f32, text: &str, color: Color32) {
        let galley = painter.layout_no_wrap(text.to_owned(), semibold(size), color);
        let at = center - galley.size() / 2.;
        painter.galley(at, galley, color);
    }

    /// Allocate room for the sign and paint it there.
    pub fn show(self, ui: &mut Ui, color: Color32) -> Response {
        let (rect, response) = ui.allocate_exact_size(vec2(20., 17.), Sense::hover());
        if ui.is_rect_visible(rect) {
            let center = pos2(rect.center().x, rect.center().y);
            self.paint_at(ui.painter(), center, color);
        }
        response
    }
}
