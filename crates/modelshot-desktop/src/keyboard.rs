//! Shortcuts that work on every keyboard.
//!
//! A shortcut is written with a character, such as Ctrl and `/`. The system
//! reports the character that a key types in the chosen layout, and the place
//! of that key on a US keyboard. Neither is enough by itself. By place alone,
//! Ctrl and K would be another letter in Dvorak. By character alone, Ctrl and
//! 4 would not exist in France, where that key types an apostrophe.
//!
//! So the character decides, and the toolkit already takes the place for a
//! character that it does not know, such as a Cyrillic letter. What is left
//! are keys that type a sign where a shortcut means a digit or another sign.
//! They are settled here, before anything reads the input, so the rest of the
//! application compares keys as if there were one layout.
use eframe::egui::{self, Context, Event, Key, Modifiers, RawInput};

pub fn install(ctx: &Context) {
    ctx.add_plugin(Keyboard);
}

struct Keyboard;

impl egui::Plugin for Keyboard {
    fn debug_name(&self) -> &'static str {
        "keyboard"
    }

    fn input_hook(&mut self, _ctx: &Context, input: &mut RawInput) {
        input.events.retain_mut(|event| {
            let Event::Key {
                key,
                physical_key,
                pressed,
                modifiers,
                ..
            } = event
            else {
                return true;
            };
            // On Windows, Ctrl with Alt is another way to press AltGr, which
            // types characters such as @. No shortcut has Alt in it.
            if *pressed && modifiers.command && modifiers.alt && character(*key) {
                return false;
            }
            *key = meant(*key, *physical_key, modifiers);
            true
        });
    }
}

/// The key that a shortcut knows. `place` is where it is on a US keyboard.
fn meant(key: Key, place: Option<Key>, held: &Modifiers) -> Key {
    // With Shift a key types its other character, and that one was asked for.
    if held.shift || !sign(key) {
        return key;
    }
    match place {
        // The digits with a shortcut. Their keys type signs in France, Belgium,
        // the Czech Republic or Thailand, and still have the digit printed on
        // them. The other digits have no shortcut, so their signs keep theirs,
        // such as the minus of a French keyboard.
        Some(
            digit @ (Key::Num0 | Key::Num1 | Key::Num2 | Key::Num3 | Key::Num4 | Key::Num5),
        ) => digit,
        // Cyrillic keyboards have the slash printed here and type a period.
        // Without Ctrl it stays one, or the file dialog would take the first
        // letter of a search like ".json" for its own shortcut.
        Some(Key::Slash) if key == Key::Period && held.command => Key::Slash,
        _ => key,
    }
}

/// Whether the key types a letter, a digit or a sign.
fn character(key: Key) -> bool {
    // Letters and digits are the keys with a name of one letter.
    key.name().len() == 1 || sign(key)
}

fn sign(key: Key) -> bool {
    matches!(
        key,
        Key::Colon
            | Key::Comma
            | Key::Backslash
            | Key::Slash
            | Key::Pipe
            | Key::Questionmark
            | Key::Exclamationmark
            | Key::OpenBracket
            | Key::CloseBracket
            | Key::OpenCurlyBracket
            | Key::CloseCurlyBracket
            | Key::Backtick
            | Key::Minus
            | Key::Period
            | Key::Plus
            | Key::Equals
            | Key::Semicolon
            | Key::Quote
    )
}
