//! Clicks that come faster than somebody can read what they opened.
use super::*;
use egui::{Id, Sense, UiBuilder};

const SPOT: Rect = Rect::from_min_max(Pos2::new(100., 100.), Pos2::new(140., 130.));

/// Two buttons that can change places, and how often each was pressed.
struct Desk {
    ctx: Context,
    time: f64,
    /// The first press takes the first button away.
    changes: bool,
    pressed: [u32; 2],
}

impl Desk {
    fn new(changes: bool) -> Self {
        Self {
            ctx: test_context(),
            time: 1.,
            changes,
            pressed: [0; 2],
        }
    }

    fn draw(&mut self, pause: f64, events: Vec<Input>) {
        self.time += pause;
        let input = RawInput {
            time: Some(self.time),
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, WINDOW)),
            events,
            ..Default::default()
        };
        let ctx = self.ctx.clone();
        let output = ctx.run_ui(input, |ui| {
            let shown = usize::from(self.changes && self.pressed[0] > 0);
            let page = ui.new_child(UiBuilder::new().scope_id(Id::unique(("page", shown))));
            let button = page.interact(SPOT, page.scope_id().with("button"), Sense::click());
            self.pressed[shown] += u32::from(button.clicked());
        });
        output.drop_without_applying_deltas();
    }

    fn click(&mut self, pause: f64, pos: Pos2) {
        for (pause, pressed) in [(pause, true), (0.02, false)] {
            let button = Input::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            self.draw(pause, vec![Input::PointerMoved(pos), button]);
        }
    }
}

/// On a slow computer one picture of the new page is enough to be in the way.
#[test]
fn clicks_in_a_row_belong_to_the_first_control() {
    for pictures in 0..4 {
        let mut desk = Desk::new(true);
        desk.draw(0., vec![]);
        for _ in 0..4 {
            desk.click(0.1, SPOT.center());
            for _ in 0..pictures {
                desk.draw(0.05, vec![]);
            }
        }
        assert_eq!(desk.pressed, [1, 0], "{pictures} pictures in between");
        // After a pause a click means what is there now.
        desk.click(0.6, SPOT.center());
        assert_eq!(desk.pressed, [1, 1]);
    }
}

/// Somebody who clicks steadily, as to remove one row after the other, is not
/// held up for good.
#[test]
fn a_steady_row_of_clicks_goes_on() {
    let mut desk = Desk::new(true);
    desk.draw(0., vec![]);
    for _ in 0..5 {
        desk.click(0.4, SPOT.center());
    }
    // The second one came as soon as a slow double click.
    assert_eq!(desk.pressed, [1, 3]);
}

/// The toolkit takes a click a few points beside a button, so every one of a
/// quick row has to count there as well.
#[test]
fn quick_clicks_count_on_a_button_that_stays() {
    for beside in [-10., -1., 0., 1., 4.] {
        let mut desk = Desk::new(false);
        desk.draw(0., vec![]);
        for _ in 0..6 {
            desk.click(0.15, SPOT.right_center() + vec2(beside, 0.));
        }
        assert_eq!(desk.pressed, [6, 0], "{beside} points beside it");
    }
}
