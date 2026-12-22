//! The second click of a double click belongs to the control that got the
//! first one. If the page changed in between, another control is below the
//! pointer now, and nobody has seen it yet, so it must not act.
use eframe::egui::{self, Context, Event, Id, LayerId, PointerButton, Pos2, RawInput, Ui, Vec2};

/// The longest pause between the two clicks. Windows and macOS allow half a
/// second, and the toolkit counts less.
const PAUSE: f64 = 0.5;
/// Any more clicks in a row are this fast. Slower ones, as from somebody who
/// removes one row after the other, are meant one by one.
const ROW: f64 = 0.3;

struct Click {
    control: Id,
    /// Two pages can give the same number to different controls. Their size
    /// tells them apart, and a control that only moved keeps it.
    size: Vec2,
    time: f64,
    /// The last press that was dropped for it.
    again: f64,
    pos: Pos2,
}

#[derive(Default)]
struct Clicks {
    last: Option<Click>,
    /// The press never arrived, so its end would confuse.
    dropped: bool,
}

pub fn install(ctx: &Context) {
    ctx.add_plugin(Clicks::default());
}

impl Click {
    /// Whether the last frame drew the control on top at the same place. The
    /// toolkit takes a click a little beside a control as well.
    fn still_there(&self, ctx: &Context) -> bool {
        let layer = ctx.layer_id_at(self.pos).unwrap_or(LayerId::background());
        let beside = ctx.global_style().interaction.interact_radius;
        ctx.viewport(|v| {
            // Before a frame begins, this is the one on the screen.
            v.prev_pass.widgets.get(self.control).is_some_and(|now| {
                now.layer_id == layer
                    && now.interact_rect.distance_to_pos(self.pos) <= beside
                    && (now.rect.size() - self.size).length() < 1.
            })
        })
    }
}

impl egui::Plugin for Clicks {
    fn debug_name(&self) -> &'static str {
        "clicks"
    }

    fn input_hook(&mut self, ctx: &Context, input: &mut RawInput) {
        let slack = ctx.options(|o| o.input_options.max_click_dist);
        let now = input.time.unwrap_or_else(|| ctx.input(|i| i.time));
        input.events.retain(|event| {
            let Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                ..
            } = *event
            else {
                return true;
            };
            if !pressed {
                return !std::mem::take(&mut self.dropped);
            }
            self.dropped = self.last.as_mut().is_some_and(|last| {
                let soon = now - last.time <= PAUSE || now - last.again <= ROW;
                let gone = soon && last.pos.distance(pos) < slack && !last.still_there(ctx);
                if gone {
                    // A third click belongs to the first one as well.
                    last.again = now;
                }
                gone
            });
            !self.dropped
        });
    }

    fn on_end_pass(&mut self, ui: &mut Ui) {
        let (time, pos) = ui.input(|i| (i.time, i.pointer.interact_pos()));
        let clicked = ui.ctx().viewport(|v| {
            let control = v.interact_widgets.clicked?;
            Some((control, v.prev_pass.widgets.get(control)?.rect.size()))
        });
        if let (Some((control, size)), Some(pos)) = (clicked, pos) {
            self.last = Some(Click {
                control,
                size,
                time,
                again: time,
                pos,
            });
        }
    }
}
