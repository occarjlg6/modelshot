//! The manual and the help beside every option. An option without help, a
//! sign that leads nowhere and a click that does more than ask are all found
//! here, on every screen the other checks draw.
use super::*;
use crate::help::{Help, Kind, Target, Topic};
use egui::{Key, LayerId};
use modelshot_guide::{Place, manual};
use std::collections::BTreeSet;

/// Tall enough for every page, so nothing has to be scrolled into view.
const TALL: Vec2 = vec2(WINDOW.x, 9000.);

fn place(address: &str) -> Place {
    manual().find(address).unwrap()
}

pub(super) fn screens() -> Vec<Screen> {
    vec![
        // It floats where a window has no room for both, and is beside the
        // page in all others.
        manual_screen("manual, beside a form", |_, app, _| {
            app.page = Page::New;
            hosted(app);
            app.shell.book.read(place("schedule"));
        }),
        manual_screen("manual, beside a comparison", |f, app, _| {
            compare(app, &f.pair);
            app.shell.book.read(place("authorize-a-check"));
        }),
        manual_screen("manual, after a link", |_, app, _| {
            app.shell.book.read(place("timeout"));
            app.shell.book.read(place("number-of-checks"));
        }),
        manual_screen("manual, contents", |_, app, _| {
            app.shell.book.read(place("seed"));
            app.shell.book.contents = true;
        }),
        manual_screen("manual, search", |_, app, _| {
            app.shell.book.read(place("seed"));
            app.shell.book.query = "token".into();
        }),
        manual_screen("manual, nothing found", |_, app, _| {
            app.shell.book.read(place("seed"));
            app.shell.book.query = "xyzzy".into();
        }),
        manual_screen("manual, beside a run", |_, app, _| {
            app.editor.name = LONG_NAME.into();
            job(app, false);
            app.shell.book.read(place("check-progress"));
        }),
        screen("manual, as a page", "Save as PDF…", |_, app, _| {
            app.shell.book.open_page();
        }),
        screen(
            "manual, as a page, search",
            "Save as PDF…",
            |_, app, _| {
                app.shell.book.open_page();
                app.shell.book.query = "key".into();
            },
        ),
        dialog("manual, over a dialog", "Manual", |f, app, ctx| {
            open(app, &f.pair[1]);
            app.perform(Action::PrepareReview("replay-001".into(), 1))
                .unwrap();
            frame(app, ctx, vec![]);
            key(app, ctx, Key::F1);
        }),
    ]
}

fn manual_screen(name: &'static str, prepare: fn(&Fixture, &mut App, &Context)) -> Screen {
    Screen {
        above: Above::Perhaps,
        ..screen(name, "Manual", prepare)
    }
}

/// The controls of a page of any height, each with the layer it is on.
fn all_controls(ctx: &Context) -> Vec<(LayerId, Rect)> {
    ctx.viewport(|viewport| {
        let widgets = &viewport.prev_pass.widgets;
        let all = widgets.layers().flat_map(|(_, all)| all);
        all.filter(|w| w.enabled && w.sense.is_focusable() && w.interact_rect.is_positive())
            .map(|w| (w.layer_id, w.interact_rect))
            .collect()
    })
}

/// A sign is whole from side to side and leaves the words around it alone.
/// Says where one does not.
pub(super) fn signs(
    screen: &Screen,
    size: Vec2,
    ctx: &Context,
    output: &FullOutput,
) -> Vec<String> {
    let texts = shown(screen, output, size);
    let place = format!("{} at {}×{}", screen.name, size.x, size.y);
    let mut found = Vec::new();
    for sign in crate::help::targets(ctx) {
        let center = sign.rect.center();
        if sign.kind != Kind::Sign || ctx.layer_id_at(center) != Some(sign.layer) {
            continue;
        }
        let (topic, area) = (sign.topic, sign.rect);
        if area.width() < crate::help::SIDE - 0.5 {
            found.push(format!("{place}: the sign of {topic:?} is cut, {area:?}"));
        }
        for (_, text, clip) in &texts {
            let words = text.visual_bounding_rect().intersect(*clip);
            let common = words.intersect(area);
            if common.width() >= 1. && common.height() >= 1. {
                let words = text.galley.text();
                found.push(format!("{place}: the sign of {topic:?} covers {words:?}"));
            }
        }
    }
    found
}

/// The section that explains a point, unless only the page answers for it.
fn explained(targets: &[Target], layer: LayerId, pos: Pos2) -> Option<Topic> {
    let found = Help::at(targets, layer, pos)?;
    (found.kind != Kind::Page).then_some(found.topic)
}

#[test]
fn every_control_leads_to_a_section_and_every_topic_is_on_some_screen() {
    let ctx = test_context();
    let mut bare = Vec::new();
    let mut seen = BTreeSet::new();
    each_screen(&Fixture::new("explained"), &ctx, |screen, app| {
        // The manual does not explain its own buttons one by one.
        if app.shell.book.is_open() {
            return;
        }
        let output = settle(app, &ctx, TALL);
        let targets = crate::help::targets(&ctx);
        seen.extend(targets.iter().map(|t| t.topic));
        for (layer, area) in all_controls(&ctx) {
            if explained(&targets, layer, area.center()).is_none() {
                let words = output.shapes.iter().filter_map(|s| match &s.shape {
                    Shape::Text(t) if area.contains(t.visual_bounding_rect().center()) => {
                        Some(t.galley.text())
                    }
                    _ => None,
                });
                let words: Vec<_> = words.collect();
                bare.push(format!("{}: {words:?} at {area:?}", screen.name));
            }
        }
    });
    assert!(bare.is_empty(), "{}\n{}", bare.len(), bare.join("\n"));
    let all = Topic::ALL.iter();
    let lost: Vec<_> = all.clone().filter(|t| t.place().is_none()).collect();
    assert!(lost.is_empty(), "without a section: {lost:?}");
    let hidden: Vec<_> = all.filter(|t| !seen.contains(t)).collect();
    assert!(hidden.is_empty(), "on no screen: {hidden:?}");
}

#[test]
fn every_chapter_fits_beside_a_page_and_as_a_page() {
    let ctx = test_context();
    let w = Workspace::new("chapters");
    let mut app = w.app();
    app.page = Page::Library;
    // The least and the most room the manual gets in each of its forms.
    for (width, book) in [(1160., false), (1366., false), (880., true), (1366., true)] {
        for (chapter, text) in manual().chapters.iter().enumerate() {
            app.shell.book.read(Place {
                chapter,
                section: None,
            });
            if book {
                app.shell.book.open_page();
            }
            let size = vec2(width, 40_000.);
            let output = settle(&mut app, &ctx, size);
            check_layout(&screen("chapter", "", |_, _, _| {}), size, &output);
            let texts = shown(&screen("chapter", "", |_, _, _| {}), &output, size);
            let last = &text.sections.last().unwrap().title;
            let whole = texts.iter().any(|(_, t, _)| t.galley.text() == last);
            assert!(whole, "{:?} is not drawn to its end", text.title);
            app.shell.book.close();
        }
    }
}
