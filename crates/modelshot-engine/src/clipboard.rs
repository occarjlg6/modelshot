//! Put a picture where another program can paste it.
//!
//! The toolkit of the window can do this too, but it only writes a failure to
//! a log, and then a person pastes whatever they had copied before. Here the
//! caller learns that it failed and can offer to save the picture instead.
use arboard::ImageData;
use modelshot_card::Picture;

#[derive(Debug, thiserror::Error)]
#[error(
    "the image could not be copied, because this session has no clipboard that takes images ({0})"
)]
pub struct Refused(arboard::Error);

/// The clipboard of this session. On Linux the program that copied something
/// hands it over each time it is pasted, so this has to stay for that long.
pub struct Clipboard(arboard::Clipboard);

impl Clipboard {
    pub fn new() -> Result<Self, Refused> {
        arboard::Clipboard::new().map(Self).map_err(Refused)
    }

    pub fn copy(&mut self, picture: &Picture) -> Result<(), Refused> {
        self.0.set_image(data(picture)).map_err(Refused)
    }

    /// Copy it once more and stay until something else is copied. The call
    /// says nothing while it waits, so `copy` comes first to see that the
    /// clipboard takes the picture.
    #[cfg(target_os = "linux")]
    pub fn hold(&mut self, picture: &Picture) -> Result<(), Refused> {
        use arboard::SetExtLinux;
        let stay = self.0.set().wait();
        stay.image(data(picture)).map_err(Refused)
    }

    /// Whether the screen that the clipboard belongs to still answers. Nobody
    /// tells a program that waits when a session has ended.
    #[cfg(target_os = "linux")]
    pub fn alive(&mut self) -> bool {
        !matches!(self.0.get_text(), Err(arboard::Error::Unknown { .. }))
    }
}

fn data(picture: &Picture) -> ImageData<'_> {
    ImageData {
        width: picture.width,
        height: picture.height,
        bytes: (&picture.pixels[..]).into(),
    }
}
