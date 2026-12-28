//! The dialog that makes a picture of a result for a post. The preview is the
//! picture itself, so nothing is copied or saved that was not seen before.
use super::*;
use crate::icons::Icon;
use crate::overlay::Dialog;
use eframe::egui::{Role, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};
use modelshot_engine::{
    card::{self, Card, Picture, WIDTH},
    share::{named, picture, published, text},
    storage::unwritable,
};

#[cfg(not(test))]
pub(super) use modelshot_engine::clipboard::Clipboard;
/// A test must not take away what the person at this computer has copied.
#[cfg(test)]
pub(super) use tests::share::Clipboard;

/// The result that is being shared. It keeps its own snapshots, so a run that
/// ends in the meantime does not change the picture.
pub(super) struct Sharing {
    before: Option<Arc<Opened>>,
    latest: Arc<Opened>,
    card: Card,
    /// It starts as the window is, light or dark.
    dark: Option<bool>,
    /// Whether the picture names a benchmark that is not built in.
    named: bool,
    preview: Option<Preview>,
    /// The dialog for the file was opened with the keyboard, so the cursor
    /// returns to its button.
    returns: bool,
    /// What happened to the picture as it is now.
    said: Option<(Tone, String)>,
}

struct Preview {
    width: u16,
    dark: bool,
    texture: egui::TextureHandle,
}

/// What stands around the preview from the top of the window to its bottom.
const AROUND: f32 = 250.;

impl Sharing {
    pub fn picture(&self) -> Picture {
        self.card.draw(self.palette(), WIDTH)
    }

    #[cfg(test)]
    pub fn said_in_words(&self) -> String {
        text(&self.card)
    }

    fn palette(&self) -> &'static card::Palette {
        match self.dark {
            Some(true) => &card::DARK,
            _ => &card::LIGHT,
        }
    }

    /// As large as the window allows, in the pixels of this screen.
    fn show(&mut self, ui: &mut Ui) {
        let dark = *self.dark.get_or_insert(ui.visuals().dark_mode);
        let (wide, tall) = self.card.size();
        let room = vec2(
            ui.available_width(),
            (ui.ctx().content_rect().height() - AROUND).max(120.),
        );
        let scale = (room.x / wide).min(room.y / tall);
        let dots = ui.ctx().pixels_per_point();
        let width = (wide * scale * dots).round().clamp(1., f32::from(WIDTH)) as u16;
        let known = self.preview.as_ref();
        if known.is_none_or(|p| (p.width, p.dark) != (width, dark)) {
            let small = self.card.draw(self.palette(), width);
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [small.width, small.height],
                &small.pixels,
            );
            let options = egui::TextureOptions::LINEAR;
            self.preview = Some(Preview {
                width,
                dark,
                texture: ui.ctx().load_texture("shared-picture", image, options),
            });
        }
        let Some(preview) = &self.preview else {
            return;
        };
        let line = colors(ui).line_strong;
        ui.vertical_centered(|ui| {
            let size = preview.texture.resolution_vec2() / dots;
            let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
            response.widget_info(|| WidgetInfo::labeled(Role::Image, true, text(&self.card)));
            let whole = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.));
            let painter = ui.painter();
            painter.image(preview.texture.id(), rect, whole, egui::Color32::WHITE);
            painter.rect_stroke(rect, 0, Stroke::new(1.0_f32, line), StrokeKind::Outside);
        });
    }
}

impl App {
    /// The snapshots of the page in front: both on Compare, otherwise one.
    pub(super) fn share(&mut self) -> Result<()> {
        let latest = self.current.clone().ok_or(t!("Open a check."))?;
        let before = self
            .baseline
            .clone()
            .filter(|_| self.page == Page::Compare && self.comparison.is_some());
        let name = published(&study(&latest)?.run().plan, &self.home);
        let card = self.card(before.as_deref(), &latest, name)?;
        self.sharing = Some(Sharing {
            before,
            latest,
            card,
            dark: None,
            named: name,
            preview: None,
            returns: false,
            said: None,
        });
        self.shell.dialog = Some(Dialog::Share);
        Ok(())
    }

    /// Whether the page in front shows a result that a picture can tell.
    pub(super) fn sharable(&self) -> bool {
        let studied = self.current.as_ref().is_some_and(|o| o.study().is_some());
        match self.page {
            Page::Inspect => studied,
            Page::Compare => studied && self.comparison.is_some(),
            _ => false,
        }
    }

    fn card(&self, before: Option<&Opened>, latest: &Opened, name: bool) -> Result<Card> {
        let before = before.map(study).transpose()?;
        let card = picture(before, study(latest)?, name)?;
        // The names in it were typed by somebody, and a picture is made to be
        // shared.
        let said = text(&card);
        self.free_of_keys(|key| key.check(&said))?;
        Ok(card)
    }

    pub(super) fn share_dialog(&mut self, ui: &mut Ui) {
        let Some(mut sharing) = self.sharing.take() else {
            return;
        };
        sharing.show(ui);
        ui.add_space(space::S);
        let before = (sharing.dark, sharing.named);
        if sharing.latest.study().is_some_and(|r| named(&r.run().plan)) {
            tick(
                ui,
                &mut sharing.named,
                t!("Show the name of the question set"),
            )
            .about(ui, Topic::Share);
        }
        let mut wanted = None;
        egui::Sides::new().height(CONTROL).show(
            ui,
            |ui| {
                let dark = sharing.dark.get_or_insert_default();
                help::about(ui, Topic::Share, |ui| {
                    let looks = [
                        (false, t!("Light" as theme).into()),
                        (true, t!("Dark" as theme).into()),
                    ];
                    segmented(ui, dark, &looks);
                });
            },
            |ui| {
                ui.spacing_mut().item_spacing.x = 7.;
                let copy = Push::new(Look::Primary, t!("Copy image")).icon(Icon::Copy);
                if copy.show(ui).about(ui, Topic::Share).clicked() {
                    wanted = Some(Way::Copy);
                }
                let save = companion(ui, t!("Save image…")).about(ui, Topic::Share);
                if save.clicked() {
                    sharing.returns = save.has_focus();
                    wanted = Some(Way::Save);
                } else if sharing.returns {
                    let held = |i: &egui::InputState| {
                        i.key_down(egui::Key::Enter) || i.key_down(egui::Key::Space)
                    };
                    if !ui.input(held) {
                        save.request_focus();
                        sharing.returns = false;
                    }
                }
                if quiet(ui, t!("Copy text"))
                    .about(ui, Topic::Share)
                    .on_hover_text(t!("The same result in words, for the text of a post."))
                    .clicked()
                {
                    wanted = Some(Way::Text);
                }
            },
        );
        if before != (sharing.dark, sharing.named) {
            sharing.said = None;
        }
        if before.1 != sharing.named {
            let old = sharing.before.as_deref();
            match self.card(old, &sharing.latest, sharing.named) {
                Ok(card) => {
                    sharing.card = card;
                    sharing.preview = None;
                }
                Err(e) => {
                    sharing.named = before.1;
                    sharing.said = Some((Tone::Bad, sentence(&e.to_string())));
                }
            }
            ui.ctx().request_repaint();
        }
        match wanted {
            Some(Way::Copy) => {
                sharing.said = Some(match self.copy_picture(&sharing.picture()) {
                    Ok(()) => (Tone::Good, say(COPIED).into_owned()),
                    Err(why) => (
                        Tone::Bad,
                        t!(
                            "{reason} Save the image instead.",
                            reason = sentence(&why.to_string())
                        ),
                    ),
                });
            }
            Some(Way::Text) => {
                ui.ctx().copy_text(text(&sharing.card));
                sharing.said = Some((
                    Tone::Good,
                    t!("Text copied. It says the same as the image.").into(),
                ));
            }
            // The file dialog takes the place of this one, which comes back
            // when no file is chosen.
            Some(Way::Save) => {
                self.shell.dialog = None;
                self.action = Some(Action::Dialog(Picker::Picture));
            }
            None => {}
        }
        match &sharing.said {
            Some((Tone::Good, said)) => {
                line(ui, 20., |ui| {
                    let c = colors(ui);
                    let (rect, _) = ui.allocate_exact_size(vec2(16., 16.), Sense::hover());
                    icons::paint_at(ui.painter(), rect.center(), 16., Icon::Check, c.good);
                    small(ui, said);
                });
            }
            Some((tone, said)) => callout(ui, *tone, said),
            None => {
                line(ui, 20., |ui| {
                    hint(
                        ui,
                        t!(
                            "It shows scores and settings, no question or answer. Nothing is uploaded."
                        ),
                    );
                });
            }
        }
        self.sharing = Some(sharing);
    }

    fn copy_picture(&mut self, picture: &Picture) -> Result<()> {
        // On Linux the program that copied a picture hands it over each time
        // it is pasted, so the clipboard stays open as long as the window.
        let clipboard = match &mut self.clipboard {
            Some(clipboard) => clipboard,
            none => none.insert(Clipboard::new()?),
        };
        let copied = clipboard.copy(picture);
        if copied.is_err() {
            // The next try starts afresh.
            self.clipboard = None;
        }
        Ok(copied?)
    }

    /// The dialog ends with the file. When there is none, it comes back as it
    /// was and says why.
    pub(super) fn save_picture(&mut self, path: &std::path::Path) {
        let Some(mut sharing) = self.sharing.take() else {
            return;
        };
        if let Err(e) = write(&sharing.picture(), path) {
            sharing.said = Some((Tone::Bad, sentence(&e.to_string())));
            self.sharing = Some(sharing);
            self.shell.dialog = Some(Dialog::Share);
            return;
        }
        self.status = Some((
            t!("Saved the image to {file}", file = path.display()),
            false,
        ));
    }
}

fn write(picture: &Picture, path: &std::path::Path) -> Result<()> {
    require_new(path)?;
    Ok(write_new(path, &picture.png()?).map_err(|e| unwritable(path, e))?)
}

enum Way {
    Copy,
    Save,
    Text,
}

const COPIED: &str = if cfg!(target_os = "linux") {
    mark!("Image copied. Paste it into your post before you close Modelshot.")
} else {
    mark!("Image copied. Paste it into your post.")
};

fn study(opened: &Opened) -> Result<&Record> {
    Ok(opened.study().ok_or(t!(
        "A check from the first version of Modelshot has no image to share."
    ))?)
}
