//! Whether a copied image can be pasted, asked of the system itself. It takes
//! what is on the clipboard, so it only runs where somebody asks for it, such
//! as on the disposable machines of the checks:
//!
//! ```sh
//! cargo test -p modelshot -- --ignored system_clipboard
//! ```
mod common;

use common::Workspace;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::process::Command;

/// Width, height and the colors of every pixel, without transparency.
fn colors(path: &Path) -> (u32, u32, Vec<[u8; 3]>) {
    let mut file = png::Decoder::new(BufReader::new(File::open(path).unwrap()));
    file.set_transformations(png::Transformations::normalize_to_color8());
    let mut image = file.read_info().unwrap();
    let mut bytes = vec![0; image.output_buffer_size().unwrap()];
    let shape = image.next_frame(&mut bytes).unwrap();
    let step = shape.color_type.samples();
    assert!(step >= 3, "{:?}", shape.color_type);
    let bytes = &bytes[..shape.buffer_size()];
    let pixels = bytes.chunks_exact(step).map(|p| [p[0], p[1], p[2]]);
    (shape.width, shape.height, pixels.collect())
}

/// Pastes into a PNG file with what each system brings.
fn paste(path: &Path) -> Command {
    let file = path.to_str().unwrap();
    if cfg!(target_os = "macos") {
        let mut script = Command::new("osascript");
        script
            .args(["-e", "set pasted to the clipboard as «class PNGf»"])
            .arg("-e")
            .arg(format!(
                "set f to open for access POSIX file \"{file}\" with write permission"
            ))
            .args(["-e", "write pasted to f", "-e", "close access f"]);
        script
    } else if cfg!(windows) {
        let mut shell = Command::new("powershell");
        shell.args(["-NoProfile", "-STA", "-Command"]).arg(format!(
            "Add-Type -AssemblyName System.Windows.Forms, System.Drawing; \
                 [System.Windows.Forms.Clipboard]::GetImage().Save('{file}', \
                 [System.Drawing.Imaging.ImageFormat]::Png)"
        ));
        shell
    } else {
        let mut shell = Command::new("sh");
        shell
            .args([
                "-c",
                "exec xclip -selection clipboard -t image/png -o > \"$0\"",
            ])
            .arg(file);
        shell
    }
}

#[ignore = "takes what is on the clipboard"]
#[test]
fn system_clipboard_hands_over_the_image_that_was_saved() {
    let dir = Workspace::new();
    dir.cli(&["snapshot", "--seed", "1", "--out", "a.modelshot"], true);
    let told = dir.cli(
        &["share", "a.modelshot", "--copy", "--out", "saved.png"],
        true,
    );
    assert!(told.contains("Copied the image."), "{told}");
    let pasted = dir.0.join("pasted.png");
    let output = paste(&pasted).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let (saved, pasted) = (colors(&dir.0.join("saved.png")), colors(&pasted));
    assert_eq!((saved.0, saved.1), (pasted.0, pasted.1), "{output:?}");
    // A system may convert the colors for its screen, but only slightly.
    let far = |(a, b): (&[u8; 3], &[u8; 3])| (0..3).any(|i| a[i].abs_diff(b[i]) > 8);
    let wrong = saved.2.iter().zip(&pasted.2).filter(|p| far(*p)).count();
    assert_eq!(wrong, 0, "of {} pixels", saved.2.len());
}
