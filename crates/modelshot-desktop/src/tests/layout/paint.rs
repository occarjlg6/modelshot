//! Pictures of every screen, for a person to look at. They need no display.
//!
//! ```sh
//! MODELSHOT_PAINT=pictures MODELSHOT_LANGUAGE=de cargo test -p modelshot-desktop paint_every -- --ignored
//! ```
//!
//! `MODELSHOT_SCREEN` picks the screens that have these words in their name,
//! `MODELSHOT_SIZE` such as `940x640` the size of the window, and
//! `MODELSHOT_THEME` the theme, `light` or `dark`.
use super::*;
use eframe::icon_data::IconDataExt;
use egui::{
    ClippedPrimitive, ColorImage, ImageData, Mesh, TextureId, TexturesDelta, epaint::Primitive,
};
use modelshot_lang::{Language, speak_here};
use std::collections::HashMap;

const SCALE: f32 = 2.;

/// The letters and the pictures that a frame can show, such as the preview of
/// an image to share.
#[derive(Default)]
struct Pictures(HashMap<TextureId, ColorImage>);

impl Pictures {
    fn keep(&mut self, delta: &TexturesDelta) {
        for (id, changes) in &delta.set {
            // The letters grow piece by piece, and the context has them whole.
            if *id == TextureId::default() {
                continue;
            }
            for change in changes {
                assert!(change.pos.is_none(), "a whole picture");
                let ImageData::Color(image) = &change.image;
                self.0.insert(*id, image.as_ref().clone());
            }
        }
    }
}

/// The triangles of a frame as pixels, the way a graphics card draws them.
struct Canvas {
    width: usize,
    height: usize,
    /// Premultiplied, from 0 to 1.
    pixels: Vec<[f32; 4]>,
}

impl Canvas {
    fn new(size: Vec2) -> Self {
        let (width, height) = ((size.x * SCALE) as usize, (size.y * SCALE) as usize);
        Self {
            width,
            height,
            pixels: vec![[0., 0., 0., 1.]; width * height],
        }
    }

    fn draw(&mut self, primitives: &[ClippedPrimitive], pictures: &Pictures) {
        for ClippedPrimitive {
            clip_rect,
            primitive,
        } in primitives
        {
            let Primitive::Mesh(mesh) = primitive else {
                continue;
            };
            let picture = &pictures.0[&mesh.texture_id];
            let clip = *clip_rect * SCALE;
            for corners in mesh.indices.as_chunks::<3>().0 {
                self.triangle(mesh, *corners, clip, picture);
            }
        }
    }

    fn triangle(&mut self, mesh: &Mesh, corners: [u32; 3], clip: Rect, picture: &ColorImage) {
        let [a, b, c] = corners.map(|i| &mesh.vertices[i as usize]);
        let [p, q, r] = [a, b, c].map(|v| v.pos * SCALE);
        let area = (q - p).x * (r - p).y - (q - p).y * (r - p).x;
        if area.abs() < 1e-6 {
            return;
        }
        let most = |low: f32, high: f32, end: usize| {
            let from = low.floor().max(0.) as usize;
            from..(high.ceil().max(0.) as usize).min(end)
        };
        let part = Rect::from_points(&[p, q, r]).intersect(clip);
        let texel = picture.resolution().map(|n| n as f32);
        for y in most(part.top(), part.bottom(), self.height) {
            for x in most(part.left(), part.right(), self.width) {
                let at = Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                if !clip.contains(at) {
                    continue;
                }
                let side = |from: Pos2, to: Pos2| {
                    ((to - from).x * (at - from).y - (to - from).y * (at - from).x) / area
                };
                let shares = [side(q, r), side(r, p), side(p, q)];
                if shares.iter().any(|share| *share < 0.) {
                    continue;
                }
                let mix = |value: fn(&egui::epaint::Vertex) -> f32| {
                    value(a) * shares[0] + value(b) * shares[1] + value(c) * shares[2]
                };
                let (u, v) = (mix(|v| v.uv.x) * texel[0], mix(|v| v.uv.y) * texel[1]);
                let ink = sample(picture, u - 0.5, v - 0.5);
                let tint = [
                    mix(|v| f32::from(v.color.r())),
                    mix(|v| f32::from(v.color.g())),
                    mix(|v| f32::from(v.color.b())),
                    mix(|v| f32::from(v.color.a())),
                ];
                let below = &mut self.pixels[y * self.width + x];
                let cover = tint[3] / 255. * ink[3];
                for (i, below) in below.iter_mut().enumerate() {
                    *below = tint[i] / 255. * ink[i] + *below * (1. - cover);
                }
            }
        }
    }

    fn png(self) -> Vec<u8> {
        let bytes = self.pixels.iter().flatten();
        egui::IconData {
            rgba: bytes.map(|v| (v * 255.).round() as u8).collect(),
            width: self.width as u32,
            height: self.height as u32,
        }
        .to_png_bytes()
        .unwrap()
    }
}

fn sample(image: &ColorImage, u: f32, v: f32) -> [f32; 4] {
    let [width, height] = image.resolution();
    let texel = |x: f32, y: f32| {
        let x = (x.max(0.) as usize).min(width - 1);
        let y = (y.max(0.) as usize).min(height - 1);
        image.pixels()[y * width + x].to_array().map(f32::from)
    };
    let (x, y) = (u.floor(), v.floor());
    let (right, down) = (u - x, v - y);
    let corners = [
        (texel(x, y), (1. - right) * (1. - down)),
        (texel(x + 1., y), right * (1. - down)),
        (texel(x, y + 1.), (1. - right) * down),
        (texel(x + 1., y + 1.), right * down),
    ];
    let mut mixed = [0.; 4];
    for (color, share) in corners {
        for (mixed, part) in mixed.iter_mut().zip(color) {
            *mixed += part / 255. * share;
        }
    }
    mixed
}

#[test]
#[ignore = "writes pictures for a person to look at"]
fn paint_every_screen() {
    let asked = |name: &str| std::env::var(name).unwrap_or_default();
    let folder = PathBuf::from(asked("MODELSHOT_PAINT"));
    assert!(!folder.as_os_str().is_empty(), "say where: MODELSHOT_PAINT");
    let language = Language::from_code(&asked("MODELSHOT_LANGUAGE")).unwrap_or_default();
    let wanted = asked("MODELSHOT_SCREEN");
    let size = match asked("MODELSHOT_SIZE").split_once('x') {
        Some((width, height)) => vec2(width.parse().unwrap(), height.parse().unwrap()),
        None => WINDOW,
    };
    fs::create_dir_all(&folder).unwrap();
    let ctx = test_context();
    let theme = asked("MODELSHOT_THEME");
    let mut pictures = Pictures::default();
    let mut number = 0;
    each_screen(&Fixture::new("paint"), &ctx, |screen, app| {
        number += 1;
        if !screen.name.contains(&wanted) {
            return;
        }
        app.interface.language = Some(language.code().into());
        match theme.as_str() {
            "light" => ctx.set_theme(Theme::Light),
            "dark" => ctx.set_theme(Theme::Dark),
            _ => {}
        }
        speak_here(language);
        let mut draw = |app: &mut App| {
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
                ..Default::default()
            };
            let window = input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap();
            window.native_pixels_per_point = Some(SCALE);
            let mut output = ctx.run_ui(input, |ui| {
                app.tick(ui.ctx());
                app.frame(ui);
            });
            pictures.keep(&output.textures_delta);
            output.textures_delta.clear();
            output
        };
        draw(app);
        draw(app);
        let output = draw(app);
        let primitives = ctx.tessellate(output.shapes, SCALE);
        let letters = ctx.fonts_mut(|fonts| fonts.image());
        pictures.0.insert(TextureId::default(), letters);
        let mut canvas = Canvas::new(size);
        canvas.draw(&primitives, &pictures);
        let name = screen.name.replace(", ", "-").replace(' ', "-");
        let path = folder.join(format!("{number:03}-{name}.png"));
        fs::write(path, canvas.png()).unwrap();
        speak_here(Language::English);
    });
}
