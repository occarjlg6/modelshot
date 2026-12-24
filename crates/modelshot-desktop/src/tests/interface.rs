//! The size of text, the window and the settings that outlive it.
use super::*;
use egui::{Modifiers, MouseWheelUnit, ViewportCommand, ViewportId};
use modelshot_engine::interface::{Sidebar, TextSize, Theme, Window};
use modelshot_lang::{Language, current, speak_here, t};

/// A window on a display, both in points of the display.
struct Desk {
    display: Option<Vec2>,
    window: Vec2,
    /// Pixels in a point of the display.
    pixels: f32,
    maximized: bool,
    closing: bool,
}

impl Desk {
    fn new(window: Vec2) -> Self {
        Self {
            display: Some(vec2(2560., 1440.)),
            window,
            pixels: 1.,
            maximized: false,
            closing: false,
        }
    }

    /// One frame the way the window drives it. Returns what it asks of the
    /// window.
    fn frame(&self, app: &mut App, ctx: &Context, events: Vec<Input>) -> Vec<ViewportCommand> {
        let scale = ctx.zoom_factor();
        let area = Rect::from_min_size(Pos2::ZERO, self.window / scale);
        let mut input = RawInput {
            screen_rect: Some(area),
            events,
            ..Default::default()
        };
        let viewport = input.viewports.get_mut(&ViewportId::ROOT).unwrap();
        viewport.monitor_size = self.display.map(|size| size / scale);
        viewport.inner_rect = Some(area);
        viewport.maximized = Some(self.maximized);
        viewport.native_pixels_per_point = Some(self.pixels);
        if self.closing {
            viewport.events.push(egui::ViewportEvent::Close);
        }
        let mut output = ctx.run_ui(input, |ui| {
            app.adapt(ui.ctx());
            app.tick(ui.ctx());
            app.frame(ui);
        });
        output.textures_delta.clear();
        output.viewport_output[&ViewportId::ROOT].commands.clone()
    }
}

fn wheel(lines: f32, unit: MouseWheelUnit, modifiers: Modifiers) -> Input {
    Input::MouseWheel {
        unit,
        delta: vec2(0., lines),
        phase: egui::TouchPhase::Move,
        source: egui::MouseWheelSource::Wheel,
        modifiers,
    }
}

fn press(key: egui::Key, modifiers: Modifiers) -> Input {
    Input::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn percent(ctx: &Context) -> u16 {
    (ctx.zoom_factor() * 100.).round() as u16
}

#[test]
fn text_starts_at_one_size_and_automatic_follows_the_display() {
    // The window of a first start at the usual size, and with Automatic.
    for (display, usual, suited, roomy) in [
        (vec2(1280., 720.), vec2(1203., 612.), 110, vec2(1203., 612.)),
        (vec2(1366., 768.), vec2(1276., 653.), 110, vec2(1276., 653.)),
        (
            vec2(1920., 1080.),
            vec2(1276., 897.),
            120,
            vec2(1392., 918.),
        ),
        (
            vec2(2560., 1440.),
            vec2(1276., 897.),
            140,
            vec2(1624., 1141.),
        ),
        (
            vec2(3840., 2160.),
            vec2(1276., 897.),
            160,
            vec2(1856., 1304.),
        ),
    ] {
        for (chosen, size, window) in [
            (None, 110, usual),
            (Some(TextSize::Automatic), suited, roomy),
        ] {
            let w = Workspace::new("display");
            let mut app = w.app();
            assert_eq!(app.interface.text_size, None, "nobody chose a size yet");
            app.interface.text_size = chosen;
            let ctx = test_context();
            let desk = Desk {
                display: Some(display),
                ..Desk::new(window::OPENING)
            };
            let commands = desk.frame(&mut app, &ctx, vec![]);
            // The first picture is thrown away until the size is right.
            assert_eq!(percent(&ctx), size, "{display:?}");
            let scale = f32::from(size) / 100.;
            let asked = commands.iter().find_map(|c| match c {
                ViewportCommand::InnerSize(points) => Some((*points * scale).round()),
                _ => None,
            });
            assert_eq!(asked, Some(window), "{display:?}");
            assert!(
                commands
                    .iter()
                    .any(|c| matches!(c, ViewportCommand::MinInnerSize(_)))
            );
            assert!(
                desk.frame(&mut app, &ctx, vec![]).is_empty(),
                "asked only once"
            );
            assert!(desk.frame(&mut app, &ctx, vec![]).is_empty());
            assert_eq!(app.interface.text_size, chosen);
        }
    }
    assert_eq!(window::suited(None), 120);
}

#[test]
fn the_wheel_with_control_and_the_keyboard_change_the_size_of_text() {
    let w = Workspace::new("zoom");
    let mut app = w.app();
    let ctx = test_context();
    let desk = Desk::new(vec2(1624., 1141.));
    desk.frame(&mut app, &ctx, vec![]);
    let control = Modifiers::CTRL | Modifiers::COMMAND;
    let line = MouseWheelUnit::Line;
    let after = |app: &mut App, events: Vec<Input>| {
        desk.frame(app, &ctx, events);
        desk.frame(app, &ctx, vec![]);
        percent(&ctx)
    };
    assert_eq!(after(&mut app, vec![wheel(1., line, control)]), 120);
    assert_eq!(after(&mut app, vec![wheel(-2., line, control)]), 100);
    // Without the key the wheel scrolls.
    assert_eq!(after(&mut app, vec![wheel(5., line, Modifiers::NONE)]), 100);
    // A touchpad sends many small distances. They add up.
    let touch = |n: usize| vec![wheel(10., MouseWheelUnit::Point, control); n];
    assert_eq!(after(&mut app, touch(3)), 100);
    assert_eq!(after(&mut app, touch(1)), 110);
    assert_eq!(
        after(&mut app, vec![press(egui::Key::Plus, control)]),
        120,
        "keyboard"
    );
    assert_eq!(
        after(&mut app, vec![press(egui::Key::Minus, control)]),
        110,
        "keyboard"
    );
    assert_eq!(after(&mut app, vec![wheel(50., line, control)]), 200);
    assert_eq!(after(&mut app, vec![wheel(-50., line, control)]), 80);
    assert_eq!(app.interface.text_size, Some(TextSize::Percent(80)));
    let shown = texts(frame(&mut app, &ctx, vec![])).join("\n");
    assert!(shown.contains("Text size 80%"), "{shown}");
    assert!(shown.contains("for 110%"), "{shown}");
    assert_eq!(after(&mut app, vec![press(egui::Key::Num0, control)]), 110);
    assert_eq!(app.interface.text_size, None);
    let shown = texts(frame(&mut app, &ctx, vec![])).join("\n");
    assert!(shown.contains("Text size 110%"), "{shown}");
    assert!(!shown.contains("for 110%"), "{shown}");
    // From the size of this display to a number, and not back to the display.
    app.interface.text_size = Some(TextSize::Automatic);
    assert_eq!(after(&mut app, vec![]), 140);
    assert_eq!(after(&mut app, vec![wheel(1., line, control)]), 150);
    assert_eq!(app.interface.text_size, Some(TextSize::Percent(150)));
    assert_eq!(after(&mut app, vec![press(egui::Key::Num0, control)]), 110);
}

#[test]
fn the_key_beside_the_wheel_is_the_one_of_this_system() {
    let w = Workspace::new("zoom-key");
    let mut app = w.app();
    app.navigate(Page::Settings);
    let ctx = test_context();
    let mut told = |system| {
        ctx.set_os(system);
        let page = visible(&mut app, &ctx);
        let line = page.lines().find(|line| line.starts_with("Or hold"));
        line.expect("the wheel is explained").to_owned()
    };
    assert!(told(egui::os::OperatingSystem::Windows).starts_with("Or hold Ctrl and"));
    let mac = told(egui::os::OperatingSystem::Mac);
    assert!(mac.contains('⌘') || mac.contains("Cmd"), "{mac}");
}

#[test]
fn sizes_move_in_round_steps_between_their_limits() {
    for (from, steps, to) in [
        (120, 1, 130),
        (125, 1, 130),
        (125, -1, 120),
        (120, -1, 110),
        (200, 1, 200),
        (80, -3, 80),
        (100, 4, 140),
        (100, 0, 100),
    ] {
        assert_eq!(window::stepped(from, steps), to, "{from} {steps:+}");
    }
}

#[test]
fn what_was_changed_is_there_after_a_restart() {
    let w = Workspace::new("restart");
    let ctx = test_context();
    let mut app = w.app();
    let mut desk = Desk::new(vec2(1500., 1000.));
    desk.frame(&mut app, &ctx, vec![]);
    let control = Modifiers::CTRL | Modifiers::COMMAND;
    desk.frame(&mut app, &ctx, vec![press(egui::Key::Comma, control)]);
    assert_eq!(app.page, Page::Settings);
    app.interface.theme = Theme::Dark;
    app.interface.sidebar = Sidebar::Compact;
    app.interface.start = Start::Benchmarks;
    app.interface.text_size = Some(TextSize::Percent(130));
    app.interface.answer_list = Some(300);
    app.interface.reduce_motion = true;
    // Still changing. Closing does not wait for it to rest.
    desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(ctx.theme(), egui::Theme::Dark);
    assert_eq!(ctx.global_style().animation_time, 0.);
    assert!(app.rail(&ctx));
    desk.maximized = true;
    desk.closing = true;
    desk.frame(&mut app, &ctx, vec![]);
    let mut kept = app.interface.clone();
    kept.window = Some(Window {
        width: 1500,
        height: 1000,
        maximized: true,
    });
    drop(app);

    let ctx = test_context();
    let mut app = w.app();
    assert_eq!(app.interface, kept);
    assert_eq!(app.page, Page::Library);
    let commands = Desk::new(vec2(1500., 1000.)).frame(&mut app, &ctx, vec![]);
    assert_eq!((percent(&ctx), ctx.theme()), (130, egui::Theme::Dark));
    // The window was created with the size it had. Nothing moves it again.
    let moved = |c: &ViewportCommand| matches!(c, ViewportCommand::InnerSize(_));
    assert!(!commands.iter().any(moved), "{commands:?}");
    // Permissions and keys have no place in this file.
    let file = fs::read_to_string(app.home.interface_path()).unwrap();
    for word in ["key", "consent", "allow", "permission", "remote"] {
        assert!(!file.contains(word), "{file}");
    }
}

#[test]
fn a_window_that_is_not_remembered_opens_as_the_first_time() {
    let w = Workspace::new("forget");
    let ctx = test_context();
    let mut app = w.app();
    app.interface.forget_window = true;
    let mut desk = Desk::new(vec2(900., 700.));
    desk.closing = true;
    desk.frame(&mut app, &ctx, vec![]);
    desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(w.app().interface.window, None);
    assert!(w.app().interface.forget_window);
}

#[test]
fn settings_that_cannot_be_saved_say_so_and_still_apply() {
    let w = Workspace::new("unsaved");
    let ctx = test_context();
    let mut app = w.app();
    // A file where the data folder belongs. One that is only missing is made.
    let blocked = app.home.0.join("file");
    fs::write(&blocked, b"").unwrap();
    app.home = Home(blocked);
    app.interface.theme = Theme::Dark;
    let mut desk = Desk::new(vec2(1200., 800.));
    desk.closing = true;
    desk.frame(&mut app, &ctx, vec![]);
    desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(ctx.theme(), egui::Theme::Dark);
    app.page = Page::Settings;
    let page = visible(&mut app, &ctx);
    assert!(page.contains("could not be saved"), "{page}");
}

#[test]
fn every_setting_can_be_changed_on_its_page_and_restored() {
    let w = Workspace::new("settings");
    let mut app = w.app();
    let ctx = test_context();
    click(&mut app, &ctx, "Settings");
    assert_eq!(app.page, Page::Settings);
    click(&mut app, &ctx, "Dark");
    click(&mut app, &ctx, "Icons only");
    click(&mut app, &ctx, "Benchmarks");
    app.interface.text_size = Some(TextSize::Percent(150));
    click(&mut app, &ctx, "Automatic");
    let changed = app.interface.clone();
    assert_eq!(changed.theme, Theme::Dark);
    assert_eq!(changed.sidebar, Sidebar::Compact);
    assert_eq!(changed.start, Start::Benchmarks);
    assert_eq!(changed.text_size, Some(TextSize::Automatic));
    click(&mut app, &ctx, "Automatic");
    // The size on screen is kept.
    assert_eq!(app.interface.text_size, Some(TextSize::Percent(120)));
    app.interface.text_size = Some(TextSize::Automatic);
    app.interface.tour_taken = true;
    click(&mut app, &ctx, "Restore defaults");
    assert_eq!(app.interface.theme, Theme::System);
    assert_eq!(app.interface.text_size, None);
    assert!(app.interface.tour_taken, "what happened is not a setting");
}

#[test]
fn a_mac_closes_and_puts_away_the_window_with_its_own_keys() {
    let ctx = test_context();
    for (pressed, wanted) in [
        (egui::Key::W, ViewportCommand::Close),
        (egui::Key::M, ViewportCommand::Minimized(true)),
    ] {
        let input = |modifiers| egui::RawInput {
            events: vec![Input::Key {
                key: pressed,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        };
        let asked = |modifiers| {
            let mut output = ctx.run_ui(input(modifiers), |ui| window::mac_keys(ui.ctx()));
            output.textures_delta.clear();
            let root = &output.viewport_output[&ViewportId::ROOT];
            root.commands.contains(&wanted)
        };
        assert!(asked(Modifiers::COMMAND));
        assert!(!asked(Modifiers::NONE));
    }
}

#[test]
fn the_defaults_also_replace_what_another_window_chose() {
    let w = Workspace::new("restore-other");
    let ctx = test_context();
    let mut app = w.app();
    click(&mut app, &ctx, "Settings");
    let before = app.home.interface();
    let mut other = before.clone();
    (other.theme, other.tour_taken) = (Theme::Dark, true);
    app.home.save_interface(&other, &before).unwrap();
    click(&mut app, &ctx, "Restore defaults");
    let mut desk = Desk::new(WINDOW);
    desk.closing = true;
    desk.frame(&mut app, &ctx, vec![]);
    let kept = app.home.interface();
    assert_eq!(kept.theme, Theme::System);
    assert!(kept.tour_taken, "what happened is not a setting");
}

#[test]
fn the_language_is_english_until_somebody_chooses_another() {
    let w = Workspace::new("language");
    let ctx = test_context();
    let mut app = w.app();
    let mut desk = Desk::new(WINDOW);
    desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(current(), Language::English);
    // The first page offers all of them, for somebody who reads no English.
    let first = visible(&mut app, &ctx);
    for language in Language::ALL {
        assert!(first.contains(language.name()), "{first}");
    }
    click(&mut app, &ctx, "Deutsch");
    app.status = Some(("Said in English".into(), false));
    desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(current(), Language::German);
    assert!(app.status.is_none());
    assert_ne!(t!("Take the tour"), "Take the tour");
    let first = visible(&mut app, &ctx);
    assert!(first.contains(t!("Take the tour")), "{first}");
    assert!(!first.contains("Take the tour"), "{first}");

    // The settings change it as well, and it is kept.
    app.page = Page::Settings;
    click(&mut app, &ctx, "Deutsch");
    click(&mut app, &ctx, "Español");
    desk.closing = true;
    desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(current(), Language::Spanish);
    drop(app);
    speak_here(Language::English);
    let mut app = w.app();
    assert_eq!(app.interface.language.as_deref(), Some("es"));
    let first = visible(&mut app, &ctx);
    assert!(first.contains(t!("Take the tour")), "{first}");
    assert_eq!(current(), Language::Spanish, "from the first frame");

    // A language that a later version knows, and one that nobody knows.
    app.interface.language = Some("tlh".into());
    desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(current(), Language::English);
}

#[test]
fn what_stays_on_screen_follows_the_language() {
    let w = Workspace::new("language-said");
    let ctx = test_context();
    let mut app = w.app();
    let desk = Desk::new(WINDOW);
    app.interface.language = Some("es".into());
    desk.frame(&mut app, &ctx, vec![]);
    // Why a schedule ended has to be read, however long it takes.
    app.page = Page::Schedule;
    app.end_schedule(broken(&modelshot_engine::Error::CheckpointBusy), true);
    let said = |app: &App| app.schedule_end.as_ref().map(|(why, _)| why());
    let spanish = said(&app);
    app.interface.language = Some("de".into());
    desk.frame(&mut app, &ctx, vec![]);
    let german = said(&app);
    assert!(german.is_some() && german != spanish, "{german:?}");

    // The defaults are English, and so is the message about them.
    app.page = Page::Settings;
    click(&mut app, &ctx, t!("Restore defaults"));
    desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(current(), Language::English);
    let back = "The interface is back to its defaults.";
    assert_eq!(app.status, Some((back.to_owned(), false)));

    // An English name still finds a setting.
    app.interface.language = Some("de".into());
    desk.frame(&mut app, &ctx, vec![]);
    let seeds = crate::find::PLACES
        .iter()
        .filter(|place| place.matches("seed"));
    assert!(seeds.count() > 0);
}

/// The least size asked for, in points of the interface.
fn least(commands: &[ViewportCommand]) -> Option<Vec2> {
    commands.iter().find_map(|c| match c {
        ViewportCommand::MinInnerSize(size) => Some(*size),
        _ => None,
    })
}

#[test]
fn the_least_window_is_told_again_for_another_size_or_display() {
    let w = Workspace::new("least-window");
    let mut app = w.app();
    let ctx = test_context();
    let mut desk = Desk::new(vec2(1624., 1141.));
    let commands = desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(least(&commands), Some(window::LEAST));
    // Another size of text, on the same display.
    app.interface.text_size = Some(TextSize::Percent(200));
    desk.frame(&mut app, &ctx, vec![]);
    let commands = desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(least(&commands), Some(window::LEAST));
    // A display where a point has more pixels.
    desk.pixels = 1.5;
    let commands = desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(least(&commands), Some(window::LEAST));
    assert!(desk.frame(&mut app, &ctx, vec![]).is_empty());
    // A small display. The window must fit on it, whatever the text.
    desk.display = Some(vec2(1280., 720.));
    let commands = desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(least(&commands), Some(vec2(1280., 720.) * 0.8 / 2.));
}

#[test]
fn a_window_from_a_larger_display_opens_inside_this_one() {
    for (left, asked) in [
        ((3000, 1900), Some(vec2(1805., 918.))),
        ((1900, 1300), Some(vec2(1805., 918.))),
        ((1700, 1300), Some(vec2(1700., 918.))),
        ((1700, 900), None),
    ] {
        let w = Workspace::new("larger-window");
        let mut app = w.app();
        let ctx = test_context();
        app.interface.window = Some(Window {
            width: left.0,
            height: left.1,
            maximized: false,
        });
        let desk = Desk {
            display: Some(vec2(1920., 1080.)),
            ..Desk::new(vec2(1200., 800.))
        };
        let commands = desk.frame(&mut app, &ctx, vec![]);
        let size = commands.iter().find_map(|c| match c {
            ViewportCommand::InnerSize(size) => Some((*size * ctx.zoom_factor()).round()),
            _ => None,
        });
        assert_eq!(size, asked, "{left:?}");
    }
}

#[test]
fn a_maximized_window_comes_back_maximized_and_keeps_its_other_size() {
    let w = Workspace::new("maximized");
    let ctx = test_context();
    let mut app = w.app();
    let before = Window {
        width: 1300,
        height: 900,
        maximized: true,
    };
    app.interface.window = Some(before);
    app.window = window::Keeper::new(app.interface.clone());
    // The system ignores the first wish, as some do.
    let mut desk = Desk::new(vec2(1300., 900.));
    let mut asked = 0;
    for _ in 0..8 {
        let commands = desk.frame(&mut app, &ctx, vec![]);
        asked += usize::from(commands.contains(&ViewportCommand::Maximized(true)));
        assert_eq!(app.interface.window, Some(before));
    }
    assert_eq!(asked, 1);
    desk.maximized = true;
    desk.window = vec2(2560., 1400.);
    desk.frame(&mut app, &ctx, vec![]);
    desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(app.interface.window, Some(before));
    // From here on the window is as the person leaves it.
    desk.maximized = false;
    desk.window = vec2(1400., 950.);
    desk.frame(&mut app, &ctx, vec![]);
    let now = app.interface.window.unwrap();
    assert_eq!((now.width, now.height, now.maximized), (1400, 950, false));
}

#[test]
fn a_check_of_the_window_neither_applies_nor_keeps_anything() {
    let w = Workspace::new("check-window");
    let mut app = w.app();
    let ctx = test_context();
    app.checking = true;
    app.interface.theme = Theme::Dark;
    app.interface.text_size = Some(TextSize::Percent(200));
    let scale = ctx.zoom_factor();
    let mut desk = Desk::new(vec2(1200., 800.));
    for closing in [false, false, true] {
        desk.closing = closing;
        assert!(desk.frame(&mut app, &ctx, vec![]).is_empty());
    }
    assert_eq!(ctx.zoom_factor(), scale);
    assert_eq!(ctx.theme(), egui::Theme::Light);
    assert!(!app.home.interface_path().exists());
}

#[test]
fn a_window_smaller_than_any_page_shows_a_part_of_it() {
    let w = Workspace::new("small-window");
    let mut app = w.app();
    let ctx = test_context();
    let shown = |app: &mut App, size: Vec2| {
        frame_at(app, &ctx, size, vec![]);
        frame_at(app, &ctx, size, vec![]);
        let output = frame_at(app, &ctx, size, vec![]);
        let texts = output.shapes.iter().filter_map(|s| match &s.shape {
            Shape::Text(t) => Some((t.galley.text().to_owned(), t.visual_bounding_rect())),
            _ => None,
        });
        texts.collect::<Vec<_>>()
    };
    // Text at 200% on a display of 1366 by 768.
    let small = Rect::from_min_size(Pos2::ZERO, vec2(640., 326.));
    for page in [Page::Snapshots, Page::New, Page::Library, Page::Settings] {
        app.navigate(page);
        let mut whole = shown(&mut app, window::LEAST);
        whole.retain(|(_, rect)| small.shrink(20.).contains_rect(*rect));
        let part = shown(&mut app, small.size());
        assert!(!whole.is_empty());
        for (text, rect) in whole {
            let same = part
                .iter()
                .any(|(t, r)| *t == text && r.min.distance(rect.min) < 1.);
            assert!(same, "{text:?} moved on {page:?}");
        }
    }
}

#[test]
fn another_size_of_text_leaves_the_cursor_and_the_page_in_their_place() {
    let w = Workspace::new("size-while-typing");
    let mut app = w.app();
    app.perform(Action::Demo).unwrap();
    let (a, _) = modelshot_engine::simulated(3).unwrap();
    app.home.save(&a, None).unwrap();
    app.perform(Action::Refresh).unwrap();
    let ctx = test_context();
    // At 140% a page fits this window and at 150% it does not. In between the
    // sidebar shrinks and the tiles of a form take a row more.
    let desk = Desk::new(vec2(1200., 800.));
    let larger = || press(egui::Key::Plus, Modifiers::CTRL | Modifiers::COMMAND);
    type Case = (fn(&mut App, &Context), fn(&App) -> String);
    let cases: [Case; 3] = [
        (
            |app, ctx| {
                app.write_benchmark();
                click(app, ctx, "Short answers");
            },
            |app| app.library.draft.as_ref().unwrap().content.name.clone(),
        ),
        (
            |app, ctx| {
                app.library.draft = None;
                app.navigate(Page::New);
                click(app, ctx, "Local server");
            },
            |app| app.editor.name.clone(),
        ),
        (
            |app, ctx| {
                app.navigate(Page::Snapshots);
                click(app, ctx, "Search snapshots");
            },
            |app| app.search.clone(),
        ),
    ];
    for (open, written) in cases {
        app.interface.text_size = Some(TextSize::Percent(110));
        open(&mut app, &ctx);
        for _ in 0..3 {
            desk.frame(&mut app, &ctx, vec![]);
        }
        let mut sizes = Vec::new();
        for letter in ["a", "b", "c", "d", "e", "f"] {
            desk.frame(&mut app, &ctx, vec![Input::Text(letter.into())]);
            desk.frame(&mut app, &ctx, vec![larger()]);
            desk.frame(&mut app, &ctx, vec![]);
            let room = ctx.content_rect().size();
            sizes.push(room.x >= window::LEAST.x && room.y >= window::LEAST.y);
        }
        assert!(sizes.contains(&true) && sizes.contains(&false), "{sizes:?}");
        assert_eq!(written(&app), "abcdef", "on {:?}", app.page);
        let enter = press(egui::Key::Enter, Modifiers::NONE);
        desk.frame(&mut app, &ctx, vec![enter]);
        assert_eq!(written(&app), "abcdef", "on {:?}", app.page);
    }
    assert_eq!(app.editor.provider, Provider::Compatible);
}

#[test]
fn a_page_opened_in_a_small_window_starts_at_its_top() {
    const SMALL: Vec2 = vec2(683., 384.);
    const COMMAND: Modifiers = Modifiers::CTRL.plus(Modifiers::COMMAND);
    fn press_text(app: &mut App, ctx: &Context, wanted: &str) {
        let output = frame_at(app, ctx, SMALL, vec![]);
        let at = text_place(&output, wanted).unwrap();
        press_at(app, ctx, SMALL, at.center());
    }
    fn hold(app: &mut App, ctx: &Context, key: egui::Key) {
        frame_at(app, ctx, SMALL, vec![press(key, COMMAND)]);
    }
    let w = Workspace::new("small-window-top");
    let whole = Rect::from_min_size(Pos2::ZERO, SMALL);
    type Way = (Page, fn(&mut App, &Context), &'static str);
    let ways: [Way; 6] = [
        // The last one of the sidebar but one, above Tools.
        (
            Page::Library,
            |app, ctx| {
                let mut rail: Vec<Rect> = ctx.viewport(|v| {
                    let all = v.prev_pass.widgets.layers().flat_map(|(_, all)| all);
                    let seen = all.filter(|w| w.sense.is_focusable() && w.rect.right() < 70.);
                    seen.map(|w| w.interact_rect).collect()
                });
                rail.retain(|rect| rect.is_positive());
                rail.sort_by(|a, b| a.top().total_cmp(&b.top()));
                press_at(app, ctx, SMALL, rail[rail.len() - 2].center());
            },
            "Settings",
        ),
        (
            Page::New,
            |app, ctx| hold(app, ctx, egui::Key::Comma),
            "Settings",
        ),
        (
            Page::Library,
            |app, ctx| hold(app, ctx, egui::Key::N),
            "New snapshot",
        ),
        // Two pages of the same part of the sidebar.
        (
            Page::Library,
            |app, ctx| press_text(app, ctx, "BIG-Bench Extra Hard"),
            "Back",
        ),
        (Page::Library, |app, _| app.write_benchmark(), "Back"),
        (
            Page::Library,
            |app, ctx| {
                app.write_benchmark();
                for _ in 0..3 {
                    frame_at(app, ctx, SMALL, vec![]);
                }
                turn_wheel(app, ctx, SMALL, -4000.);
                press_text(app, ctx, "Paste questions from a spreadsheet");
            },
            "Import from a spreadsheet",
        ),
    ];
    for (from, open, first) in ways {
        let mut app = w.app();
        let ctx = test_context();
        app.navigate(from);
        for _ in 0..3 {
            frame_at(&mut app, &ctx, SMALL, vec![]);
        }
        // Its own contents first, and then the whole page.
        turn_wheel(&mut app, &ctx, SMALL, -4000.);
        turn_wheel(&mut app, &ctx, SMALL, -4000.);
        open(&mut app, &ctx);
        frame_at(&mut app, &ctx, SMALL, vec![]);
        let at = text_place(&frame_at(&mut app, &ctx, SMALL, vec![]), first);
        let top = at.is_some_and(|at| at.top() > 0. && at.bottom() < whole.height() / 3.);
        assert!(top, "{first} from {from:?}: {at:?}");
    }
}

#[test]
fn a_part_of_a_page_follows_the_keyboard_and_a_new_page_starts_at_its_top() {
    let w = Workspace::new("small-window-keys");
    let mut app = w.app();
    let ctx = test_context();
    let size = vec2(640., 340.);
    let whole = Rect::from_min_size(Pos2::ZERO, size);
    app.navigate(Page::New);
    for _ in 0..3 {
        frame_at(&mut app, &ctx, size, vec![]);
    }
    let mut seen = 0;
    for step in 0..30 {
        frame_at(
            &mut app,
            &ctx,
            size,
            vec![press(egui::Key::Tab, Modifiers::NONE)],
        );
        // It scrolls to the control in a few steps.
        for _ in 0..4 {
            frame_at(&mut app, &ctx, size, vec![]);
        }
        let Some(id) = ctx.memory(|m| m.focused()) else {
            continue;
        };
        let at = ctx.read_response(id).map(|r| r.rect).unwrap();
        seen += 1;
        assert!(
            whole.expand(1.).contains(at.center()),
            "step {step}: {at:?} is out of sight"
        );
    }
    assert!(seen > 20, "{seen}");
    // Somewhere down there. The next page is not opened in its middle.
    turn_wheel(&mut app, &ctx, size, -4000.);
    app.navigate(Page::Settings);
    for _ in 0..3 {
        frame_at(&mut app, &ctx, size, vec![]);
    }
    let output = frame_at(&mut app, &ctx, size, vec![]);
    let title = output.shapes.iter().find_map(|s| match &s.shape {
        Shape::Text(t) if t.galley.text() == "Settings" => Some(t.visual_bounding_rect()),
        _ => None,
    });
    assert!(whole.contains_rect(title.unwrap()), "{title:?}");
}

#[test]
fn a_window_that_opened_with_its_size_is_not_changed_again() {
    let asked = |app: &mut App| {
        let ctx = test_context();
        let desk = Desk::new(vec2(1200., 800.));
        let mut commands = (0..6).flat_map(|_| desk.frame(app, &ctx, vec![]));
        commands.any(|c| matches!(c, ViewportCommand::InnerSize(_)))
    };
    let w = Workspace::new("sized");
    // A first start where the display is only known after the first picture.
    assert!(asked(&mut w.app()));
    let mut app = w.app();
    app.window.sized = true;
    assert!(!asked(&mut app));
}

#[test]
fn a_window_that_is_maximized_already_gets_no_other_size() {
    let w = Workspace::new("maximized-elsewhere");
    let ctx = test_context();
    let mut app = w.app();
    // It was left on a larger display than this one.
    app.interface.window = Some(Window {
        width: 1624,
        height: 1141,
        maximized: true,
    });
    app.window = window::Keeper::new(app.interface.clone());
    let mut desk = Desk::new(vec2(1536., 820.));
    desk.display = Some(vec2(1536., 864.));
    desk.maximized = true;
    for _ in 0..6 {
        let commands = desk.frame(&mut app, &ctx, vec![]);
        let sized = |c: &ViewportCommand| matches!(c, ViewportCommand::InnerSize(_));
        assert!(!commands.iter().any(sized), "{commands:?}");
    }
}

#[test]
fn a_window_over_the_whole_display_does_not_replace_the_size_before_it() {
    let w = Workspace::new("fullscreen");
    let ctx = test_context();
    let mut app = w.app();
    let mut desk = Desk::new(vec2(1000., 700.));
    for _ in 0..4 {
        desk.frame(&mut app, &ctx, vec![]);
    }
    let before = app.interface.window;
    assert!(before.is_some_and(|w| (w.width, w.height) == (1000, 700)));
    // The window manager did it, and the application was not told.
    desk.window = desk.display.unwrap();
    for _ in 0..2 {
        desk.frame(&mut app, &ctx, vec![]);
    }
    assert_eq!(app.interface.window, before);
    desk.window = vec2(1200., 800.);
    desk.frame(&mut app, &ctx, vec![]);
    assert_eq!(app.interface.window.map(|w| w.width), Some(1200));

    // On a larger display beside the first one it is an ordinary window.
    desk.display = Some(vec2(3840., 2160.));
    desk.window = vec2(2800., 1600.);
    for _ in 0..2 {
        desk.frame(&mut app, &ctx, vec![]);
    }
    assert_eq!(app.interface.window.map(|w| w.width), Some(2800));
}

#[test]
fn copying_the_path_of_the_data_folder_says_so() {
    let w = Workspace::new("copy-path");
    let ctx = test_context();
    let mut app = w.app();
    app.navigate(Page::Settings);
    // The button is below the first settings.
    turn_wheel(&mut app, &ctx, WINDOW, -2000.);
    click(&mut app, &ctx, "Copy path");
    assert_eq!(app.status, Some(("Path copied.".into(), false)));
}
