//! Shortcuts on the keyboards of the world, and the sidebar that one of them
//! collapses.
use super::*;
use crate::shell::*;
use egui::{Id, Key, KeyboardShortcut, Modifiers, gui_zoom::kb_shortcuts::*};
use modelshot_engine::interface::Sidebar;

/// The keys of a US keyboard from left to right and from top to bottom, in the
/// order of the rows below. They are the places that every keyboard has.
const PLACES: &str = "1234567890-=QWERTYUIOP[]ASDFGHJKL;'\\ZXCVBNM,./`";

/// What the same keys type elsewhere, without Shift and with it. Only
/// the character of each key was read from the layouts of xkeyboard-config 2.41,
/// and none of its files is here. Dead keys and everything outside of ASCII are
/// `¤`, because no shortcut has them.
const LAYOUTS: &[(&str, &str, &str)] = &[
    (
        "US",
        r##"1234567890-=qwertyuiop[]asdfghjkl;'\zxcvbnm,./`"##,
        r##"!@#$%^&*()_+QWERTYUIOP{}ASDFGHJKL:"|ZXCVBNM<>?~"##,
    ),
    (
        "United Kingdom",
        r##"1234567890-=qwertyuiop[]asdfghjkl;'#zxcvbnm,./`"##,
        r##"!"¤$%^&*()_+QWERTYUIOP{}ASDFGHJKL:@~ZXCVBNM<>?¤"##,
    ),
    (
        "Spain",
        r##"1234567890'¤qwertyuiop¤+asdfghjkl¤¤¤zxcvbnm,.-¤"##,
        r##"!"¤$%&/()=?¤QWERTYUIOP¤*ASDFGHJKL¤¤¤ZXCVBNM;:_¤"##,
    ),
    (
        "Latin America",
        r##"1234567890'¤qwertyuiop¤+asdfghjkl¤{}zxcvbnm,.-|"##,
        r##"!"#$%&/()=?¤QWERTYUIOP¤*ASDFGHJKL¤[]ZXCVBNM;:_¤"##,
    ),
    (
        "Portugal",
        r##"1234567890'¤qwertyuiop+¤asdfghjkl¤¤¤zxcvbnm,.-\"##,
        r##"!"#$%&/()=?¤QWERTYUIOP*¤ASDFGHJKL¤¤¤ZXCVBNM;:_|"##,
    ),
    (
        "Brazil",
        r##"1234567890-=qwertyuiop¤[asdfghjkl¤¤]zxcvbnm,.;'"##,
        r##"!@#$%¤&*()_+QWERTYUIOP¤{ASDFGHJKL¤¤}ZXCVBNM<>:""##,
    ),
    (
        "France",
        r##"&¤"'(-¤_¤¤)=azertyuiop¤$qsdfghjklm¤*wxcvbn,;:!¤"##,
        r##"1234567890¤+AZERTYUIOP¤¤QSDFGHJKLM%¤WXCVBN?./¤~"##,
    ),
    (
        "France, BEPO",
        r##""¤¤()@+-/*=%b¤po¤¤vdljzwauie,ctsrnm¤¤yx.k'qghf$"##,
        r##"1234567890¤`B¤PO¤!VDLJZWAUIE;CTSRNM¤¤YX:K?QGHF#"##,
    ),
    (
        "Belgium",
        r##"&¤"'(¤¤!¤¤)-azertyuiop¤$qsdfghjklm¤¤wxcvbn,;:=¤"##,
        r##"1234567890¤_AZERTYUIOP¤*QSDFGHJKLM%¤WXCVBN?./+¤"##,
    ),
    (
        "Switzerland, German",
        r##"1234567890'¤qwertzuiop¤¤asdfghjkl¤¤$yxcvbnm,.-¤"##,
        r##"+"*¤%&/()=?¤QWERTZUIOP¤!ASDFGHJKL¤¤¤YXCVBNM;:_¤"##,
    ),
    (
        "Switzerland, French",
        r##"1234567890'¤qwertzuiop¤¤asdfghjkl¤¤$yxcvbnm,.-¤"##,
        r##"+"*¤%&/()=?¤QWERTZUIOP¤!ASDFGHJKL¤¤¤YXCVBNM;:_¤"##,
    ),
    (
        "Canada, French",
        r##"1234567890-=qwertyuiop¤¤asdfghjkl;¤<zxcvbnm,.¤#"##,
        r##"!"/$%?&*()_+QWERTYUIOP¤¤ASDFGHJKL:¤>ZXCVBNM'.¤|"##,
    ),
    (
        "Germany",
        r##"1234567890¤¤qwertzuiop¤+asdfghjkl¤¤#yxcvbnm,.-¤"##,
        r##"!"¤$%&/()=?¤QWERTZUIOP¤*ASDFGHJKL¤¤'YXCVBNM;:_¤"##,
    ),
    (
        "Italy",
        r##"1234567890'¤qwertyuiop¤+asdfghjkl¤¤¤zxcvbnm,.-\"##,
        r##"!"¤$%&/()=?^QWERTYUIOP¤*ASDFGHJKL¤¤¤ZXCVBNM;:_|"##,
    ),
    (
        "Denmark",
        r##"1234567890+¤qwertyuiop¤¤asdfghjkl¤¤'zxcvbnm,.-¤"##,
        r##"!"#¤%&/()=?¤QWERTYUIOP¤¤ASDFGHJKL¤¤*ZXCVBNM;:_¤"##,
    ),
    (
        "Norway",
        r##"1234567890+\qwertyuiop¤¤asdfghjkl¤¤'zxcvbnm,.-|"##,
        r##"!"#¤%&/()=?¤QWERTYUIOP¤¤ASDFGHJKL¤¤*ZXCVBNM;:_¤"##,
    ),
    (
        "Sweden",
        r##"1234567890+¤qwertyuiop¤¤asdfghjkl¤¤'zxcvbnm,.-¤"##,
        r##"!"#¤%&/()=?¤QWERTYUIOP¤¤ASDFGHJKL¤¤*ZXCVBNM;:_¤"##,
    ),
    (
        "Finland",
        r##"1234567890+¤qwertyuiop¤¤asdfghjkl¤¤'zxcvbnm,.-¤"##,
        r##"!"#¤%&/()=?¤QWERTYUIOP¤¤ASDFGHJKL¤¤*ZXCVBNM;:_¤"##,
    ),
    (
        "Iceland",
        r##"1234567890¤-qwertyuiop¤'asdfghjkl¤¤+zxcvbnm,.¤¤"##,
        r##"!"#$%&/()=¤_QWERTYUIOP¤?ASDFGHJKL¤¤*ZXCVBNM;:¤¤"##,
    ),
    (
        "Poland",
        r##"1234567890-=qwertyuiop[]asdfghjkl;'\zxcvbnm,./`"##,
        r##"!@#$%^&*()_+QWERTYUIOP{}ASDFGHJKL:"|ZXCVBNM<>?~"##,
    ),
    (
        "Czechia",
        r##"+¤¤¤¤¤¤¤¤¤=¤qwertzuiop¤)asdfghjkl¤¤¤yxcvbnm,.-;"##,
        r##"1234567890%¤QWERTZUIOP/(ASDFGHJKL"!'YXCVBNM?:_¤"##,
    ),
    (
        "Slovakia",
        r##"+¤¤¤¤¤¤¤¤¤=¤qwertzuiop¤¤asdfghjkl¤¤¤yxcvbnm,.-;"##,
        r##"1234567890%¤QWERTZUIOP/(ASDFGHJKL"!)YXCVBNM?:_¤"##,
    ),
    (
        "Hungary",
        r##"123456789¤¤¤qwertzuiop¤¤asdfghjkl¤¤¤yxcvbnm,.-0"##,
        r##"'"+!%/=()¤¤¤QWERTZUIOP¤¤ASDFGHJKL¤¤¤YXCVBNM?:_¤"##,
    ),
    (
        "Romania",
        r##"1234567890-=qwertyuiop[]asdfghjkl;'\zxcvbnm,./`"##,
        r##"!@#$%^&*()_+QWERTYUIOP{}ASDFGHJKL:"|ZXCVBNM<>?~"##,
    ),
    (
        "Slovenia",
        r##"1234567890'+qwertzuiop¤¤asdfghjkl¤¤¤yxcvbnm,.-¤"##,
        r##"!"#$%&/()=?*QWERTZUIOP¤¤ASDFGHJKL¤¤¤YXCVBNM;:_¤"##,
    ),
    (
        "Turkey",
        r##"1234567890*-qwertyu¤op¤¤asdfghjkl¤i,zxcvbnm¤¤.""##,
        r##"!'^+%&/()=?_QWERTYUIOP¤¤ASDFGHJKL¤¤;ZXCVBNM¤¤:¤"##,
    ),
    (
        "Turkey, F",
        r##"1234567890/-fg¤¤odrnhpqwuiea¤tkmly¤xj¤vc¤zsb.,+"##,
        r##"!"^$%&'()=?_FG¤IODRNHPQWU¤EA¤TKMLY¤XJ¤VC¤ZSB:;*"##,
    ),
    (
        "Lithuania",
        r##"¤¤¤¤¤¤¤¤¤¤-¤qwertyuiop[]asdfghjkl;'\zxcvbnm,./`"##,
        r##"¤¤¤¤¤¤¤¤()_¤QWERTYUIOP{}ASDFGHJKL:"|ZXCVBNM<>?~"##,
    ),
    (
        "Latvia",
        r##"1234567890-=qwertyuiop[]asdfghjkl;'\zxcvbnm,./`"##,
        r##"!@#$%^&*()_+QWERTYUIOP{}ASDFGHJKL:"|ZXCVBNM<>?~"##,
    ),
    (
        "Estonia",
        r##"1234567890+¤qwertyuiop¤¤asdfghjkl¤¤'zxcvbnm,.-¤"##,
        r##"!"#¤%&/()=?¤QWERTYUIOP¤¤ASDFGHJKL¤¤*ZXCVBNM;:_¤"##,
    ),
    (
        "Vietnam",
        r##"¤¤¤¤¤¤¤¤¤¤-¤qwertyuiop¤¤asdfghjkl;'\zxcvbnm,./`"##,
        r##"¤¤¤¤%^&*(¤_+QWERTYUIOP¤¤ASDFGHJKL:"|ZXCVBNM<>?~"##,
    ),
    (
        "Japan",
        r##"1234567890-^qwertyuiop@[asdfghjkl;:]zxcvbnm,./¤"##,
        r##"!"#$%&'()~=~QWERTYUIOP`{ASDFGHJKL+*}ZXCVBNM<>?¤"##,
    ),
    (
        "Korea",
        r##"1234567890-=qwertyuiop[]asdfghjkl;'\zxcvbnm,./`"##,
        r##"!@#$%^&*()_+QWERTYUIOP{}ASDFGHJKL:"|ZXCVBNM<>?~"##,
    ),
    (
        "US, Dvorak",
        r##"1234567890[]',.pyfgcrl/=aoeuidhtns-\;qjkxbmwvz`"##,
        r##"!@#$%^&*(){}"<>PYFGCRL?+AOEUIDHTNS_|:QJKXBMWVZ~"##,
    ),
    (
        "US, programmer Dvorak",
        r##"&[{}(=*)+]!#;,.pyfgcrl/@aoeuidhtns-\'qjkxbmwvz$"##,
        r##"%7531902468`:<>PYFGCRL?^AOEUIDHTNS_|"QJKXBMWVZ~"##,
    ),
    (
        "US, Colemak",
        r##"1234567890-=qwfpgjluy;[]arstdhneio'\zxcvbkm,./`"##,
        r##"!@#$%^&*()_+QWFPGJLUY:{}ARSTDHNEIO"|ZXCVBKM<>?~"##,
    ),
    (
        "Germany, Neo",
        r##"1234567890-¤xvlcwkhgfq¤¤uiaeosnrtdy¤¤¤¤pzbm,.j¤"##,
        r##"¤¤¤¤¤$¤¤¤¤¤¤XVLCWKHGFQ¤¤UIAEOSNRTDY¤¤¤¤PZBM¤¤J¤"##,
    ),
    (
        "Russia",
        r##"1234567890-=¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤\¤¤¤¤¤¤¤¤¤.¤"##,
        r##"!"¤;%:?*()_+¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤/¤¤¤¤¤¤¤¤¤,¤"##,
    ),
    (
        "Ukraine",
        r##"1234567890-=¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤.'"##,
        r##"!"¤;%:?*()_+¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤,¤"##,
    ),
    (
        "Belarus",
        r##"1234567890-=¤¤¤¤¤¤¤¤¤¤¤'¤¤¤¤¤¤¤¤¤¤¤\¤¤¤¤¤¤¤¤¤.¤"##,
        r##"!"¤;%:?*()_+¤¤¤¤¤¤¤¤¤¤¤'¤¤¤¤¤¤¤¤¤¤¤/¤¤¤¤¤¤¤¤¤,¤"##,
    ),
    (
        "Bulgaria",
        r##"1234567890-.,¤¤¤¤¤¤¤¤¤¤;¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤("##,
        r##"!?+"%=:/¤¤$¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤)"##,
    ),
    (
        "Serbia",
        r##"1234567890'+¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤,.-`"##,
        r##"!"#$%&/()=?*¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤;:_~"##,
    ),
    (
        "North Macedonia",
        r##"1234567890-=¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤,./¤"##,
        r##"!¤¤$%^&*()_+¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤;:?~"##,
    ),
    (
        "Greece",
        r##"1234567890-=;¤¤¤¤¤¤¤¤¤[]¤¤¤¤¤¤¤¤¤¤'\¤¤¤¤¤¤¤,./`"##,
        r##"!@#$%^&*()_+:¤¤¤¤¤¤¤¤¤{}¤¤¤¤¤¤¤¤¤¤"|¤¤¤¤¤¤¤<>?~"##,
    ),
    (
        "Israel",
        r##"1234567890-=/'¤¤¤¤¤¤¤¤][¤¤¤¤¤¤¤¤¤¤,\¤¤¤¤¤¤¤¤¤.;"##,
        r##"!@#$%^&*)(_+QWERTYUIOP}{ASDFGHJKL:"|ZXCVBNM><?~"##,
    ),
    (
        "Arabic",
        r##"1234567890-=¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤\¤¤¤¤¤¤¤¤¤¤¤"##,
        r##"!@#$%^&*)(_+¤¤¤¤¤¤`¤¤¤<>¤¤][¤¤¤¤/:"|~¤}{¤¤',.¤¤"##,
    ),
    (
        "Morocco",
        r##"&¤"'(-¤_¤¤)=azertyuiop¤$qsdfghjklm¤*wxcvbn,;:!¤"##,
        r##"1234567890¤+AZERTYUIOP¤¤QSDFGHJKLM%¤WXCVBN?./¤~"##,
    ),
    (
        "Algeria",
        r##"&¤"'(-¤_¤¤)=azertyuiop¤$qsdfghjklm¤*wxcvbn,;:!¤"##,
        r##"1234567890¤+AZERTYUIOP¤¤QSDFGHJKLM%¤WXCVBN?./¤¤"##,
    ),
    (
        "Iran",
        r##"¤¤¤¤¤¤¤¤¤¤-=¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤\¤¤¤¤¤¤¤¤./¤"##,
        r##"!¤¤¤¤¤¤*)(¤+¤¤¤¤¤¤¤¤][}{¤¤¤¤¤¤¤¤¤:¤|¤¤¤¤¤¤¤><¤¤"##,
    ),
    (
        "Armenia",
        r##"¤¤¤,¤¤¤¤)¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤"##,
        r##"¤¤¤$¤%¤¤(¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤"##,
    ),
    (
        "Georgia",
        r##"1234567890-=¤¤¤¤¤¤¤¤¤¤[]¤¤¤¤¤¤¤¤¤;'\¤¤¤¤¤¤¤,./¤"##,
        r##"!@#$%^&*()_+Q¤E¤¤YUIOP{}A¤DFGH¤KL:"|¤X¤VBNM<>?¤"##,
    ),
    (
        "Thailand",
        r##"¤/-¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤_"##,
        r##"+¤¤¤¤¤¤¤¤¤¤¤¤"¤¤¤¤¤¤¤¤¤,¤¤¤¤¤¤¤¤¤¤.¤()¤¤¤¤?¤¤¤%"##,
    ),
    (
        "India, Hindi",
        r##"¤¤¤¤¤¤¤¤¤¤-¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤,.¤¤"##,
        r##"¤¤#$%^&*()¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤"##,
    ),
    (
        "Kazakhstan",
        r##""¤¤¤¤,.¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤\¤¤¤¤¤¤¤¤¤¤("##,
        r##"!¤¤¤¤;:¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤¤/¤¤¤¤¤¤¤¤¤?)"##,
    ),
];

fn command() -> Modifiers {
    Modifiers::CTRL | Modifiers::COMMAND
}

/// The command key of a Mac, which is not Ctrl.
fn on_a_mac() -> Modifiers {
    Modifiers::MAC_CMD | Modifiers::COMMAND
}

/// A key of a layout that is pressed, the way the window reports it: by the
/// character it types, or by its place if the toolkit has no such character.
fn report(layout: usize, place: usize, shift: bool, held: Modifiers) -> Input {
    let (_, plain, shifted) = LAYOUTS[layout];
    let typed = if shift { shifted } else { plain };
    let typed = typed.chars().nth(place).unwrap().to_string();
    let physical_key = Key::from_name(&PLACES[place..=place]);
    Input::Key {
        key: Key::from_name(&typed).or(physical_key).unwrap(),
        physical_key,
        pressed: true,
        repeat: false,
        modifiers: Modifiers { shift, ..held },
    }
}

fn layout(name: &str) -> usize {
    LAYOUTS.iter().position(|l| l.0 == name).unwrap()
}

/// Where a layout has the keys that somebody presses for a shortcut with this
/// character, and whether they need Shift for it.
fn presses(layout: usize, wanted: char) -> Vec<(usize, bool)> {
    let (_, plain, shifted) = LAYOUTS[layout];
    let place = PLACES.find(wanted.to_ascii_uppercase());
    let typing = |row: &str, shift| {
        let keys = row.chars().enumerate();
        let keys = keys.filter(|(_, c)| *c == wanted);
        keys.map(|(i, _)| (i, shift)).collect::<Vec<_>>()
    };
    let digits = |(i, shift): &(usize, bool)| *shift || !"12340".contains(&PLACES[*i..=*i]);
    let mut found = match wanted {
        // Its key has the digit printed on it, whatever it types.
        '0'..='9' => [
            typing(plain, false),
            typing(shifted, true),
            vec![(place.unwrap(), false)],
        ]
        .concat(),
        'a'..='z' => typing(plain, false),
        // A digit comes before the sign on the same key.
        _ => [typing(plain, false), typing(shifted, true)]
            .concat()
            .into_iter()
            .filter(digits)
            .collect(),
    };
    // Another alphabet. Its keyboards have the US keys printed on them too.
    if found.is_empty() {
        found.extend(place.map(|i| (i, false)));
    }
    found.sort();
    found.dedup();
    found
}

const SHORTCUTS: [(char, &str, KeyboardShortcut); 16] = [
    ('n', "new snapshot", NEW_SNAPSHOT),
    ('o', "open a file", OPEN_FILE),
    ('k', "search", JUMP),
    ('f', "find", FIND),
    ('b', "sidebar", TOGGLE_SIDEBAR),
    ('1', "home", GO_HOME),
    ('2', "snapshots", GO_SNAPSHOTS),
    ('3', "benchmarks", GO_BENCHMARKS),
    ('4', "schedule", GO_SCHEDULE),
    ('5', "marketplace", GO_MARKETPLACE),
    (',', "settings", SETTINGS),
    ('/', "list of shortcuts", SHOW_KEYS),
    ('+', "larger text", ZOOM_IN),
    ('=', "larger text", ZOOM_IN_SECONDARY),
    ('-', "smaller text", ZOOM_OUT),
    ('0', "default text", ZOOM_RESET),
];

/// What a press does, by the names above.
fn answers(ctx: &Context, press: Input) -> Vec<&'static str> {
    let input = RawInput {
        events: vec![press],
        ..Default::default()
    };
    let mut found = Vec::new();
    let mut output = ctx.run_ui(input, |ui| {
        found = SHORTCUTS
            .iter()
            .filter(|(.., shortcut)| ui.input_mut(|i| i.consume_shortcut(shortcut)))
            .map(|(_, name, _)| *name)
            .collect();
    });
    output.textures_delta.clear();
    found
}

#[test]
fn every_shortcut_works_on_every_keyboard() {
    let ctx = test_context();
    let mut wrong = Vec::new();
    // A key of its own, such as those of the numeric keypad.
    let alone = |key, modifiers| Input::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    };
    for held in [command(), on_a_mac()] {
        for (key, name) in [
            (Key::Plus, "larger text"),
            (Key::Minus, "smaller text"),
            (Key::Slash, "list of shortcuts"),
        ] {
            assert_eq!(answers(&ctx, alone(key, held)), [name], "keypad");
        }
        for (i, (country, plain, shifted)) in LAYOUTS.iter().enumerate() {
            assert_eq!(plain.chars().count(), PLACES.len(), "{country}");
            assert_eq!(shifted.chars().count(), PLACES.len(), "{country}");
            for (character, name, _) in &SHORTCUTS {
                // They have it outside of the 47 keys, or behind one more level.
                if *character == '/' && ["Brazil", "Germany, Neo"].contains(country) {
                    continue;
                }
                let keys = presses(i, *character);
                // Only the plus may be missing. It is on the keypad, and the
                // equals sign does the same.
                assert!(!keys.is_empty() || *character == '+', "{country}: {name}");
                for (place, shift) in keys {
                    let found = answers(&ctx, report(i, place, shift, held));
                    if found != [*name] {
                        let key = &PLACES[place..=place];
                        let shift = if shift { "Shift and " } else { "" };
                        wrong.push(format!(
                            "{country}: Ctrl and {character} is {name}, but {shift}the key {key} gives {found:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_window_follows_keyboards_that_type_signs_for_digits() {
    let w = Workspace::new("keyboards");
    let ctx = test_context();
    let mut app = w.app();
    let press = |app: &mut App, country: &str, place: char, shift: bool, held: Modifiers| {
        let place = PLACES.find(place).unwrap();
        let press = report(layout(country), place, shift, held);
        frame(app, &ctx, vec![press]);
        frame(app, &ctx, vec![]);
    };
    for (country, place, page) in [
        ("France", '5', Page::Marketplace),
        ("Czechia", '1', Page::Home),
        ("Czechia", '2', Page::Snapshots),
        ("Thailand", '3', Page::Library),
        ("Thailand", '4', Page::Schedule),
        // Never the page that is already open.
        ("Spain", ',', Page::Settings),
        ("Greece", 'N', Page::New),
        ("France", 'M', Page::Settings),
        ("US, Dvorak", 'L', Page::New),
    ] {
        press(&mut app, country, place, false, command());
        assert_eq!(app.page, page, "{country}, {place}");
    }
    for (country, place, shift) in [
        ("Spain", '7', true),
        ("France", '.', true),
        ("Russia", '/', false),
        ("Russia", '\\', true),
        ("Israel", 'Q', false),
    ] {
        press(&mut app, country, place, shift, command());
        let open = app.shell.dialog.take();
        assert!(open == Some(overlay::Dialog::Keys), "{country}, {place}");
    }
    // The minus of a French keyboard stands on 6, which has no shortcut.
    let smaller = report(layout("France"), 5, false, command());
    assert_eq!(answers(&ctx, smaller), ["smaller text"]);
    // The sign that belongs to Shift is not the digit below it.
    let plus = report(layout("Switzerland, German"), 0, true, command());
    assert_eq!(answers(&ctx, plus), ["larger text"]);
    // A period without Ctrl is one, although the slash is printed beside it.
    let period = report(
        layout("Russia"),
        PLACES.find('/').unwrap(),
        false,
        Modifiers::NONE,
    );
    let input = RawInput {
        events: vec![period],
        ..Default::default()
    };
    let mut seen = [false; 2];
    let mut output = ctx.run_ui(input, |ui| {
        seen = [Key::Period, Key::Slash].map(|key| ui.input(|i| i.key_pressed(key)));
    });
    output.textures_delta.clear();
    assert_eq!(seen, [true, false]);

    // The tabs of a result have the digits without Ctrl.
    app.perform(Action::Demo).unwrap();
    for (country, place, tab) in [
        ("Thailand", '3', results::Tab::Answers),
        ("Thailand", '4', results::Tab::Details),
        ("Czechia", '1', results::Tab::Result),
        ("France", '2', results::Tab::Statistics),
        ("France", '4', results::Tab::Details),
        ("France", '3', results::Tab::Answers),
    ] {
        press(&mut app, country, place, false, Modifiers::NONE);
        assert!(app.reading.tab == tab, "{country}, {place}");
    }
}

#[test]
fn ctrl_with_alt_types_a_character_and_goes_nowhere() {
    let w = Workspace::new("altgr");
    let ctx = test_context();
    let mut app = w.app();
    let held = Modifiers::ALT | command();
    // An @ in Spain and an Ń in Poland, for somebody without a right Alt key.
    for (country, place) in [("Spain", 1), ("Poland", PLACES.find('N').unwrap())] {
        let press = report(layout(country), place, false, held);
        frame(&mut app, &ctx, vec![press]);
        assert_eq!(app.page, Page::Home, "{country}");
    }
    let arrow = Input::Key {
        key: Key::ArrowLeft,
        physical_key: Some(Key::ArrowLeft),
        pressed: true,
        repeat: false,
        modifiers: held,
    };
    let mut output = ctx.run_ui(
        RawInput {
            events: vec![arrow],
            ..Default::default()
        },
        |ui| assert!(ui.input(|i| i.key_pressed(Key::ArrowLeft))),
    );
    output.textures_delta.clear();
}

/// The button of the sidebar, by the name it reports, and where it is.
fn toggle(app: &mut App, ctx: &Context, size: Vec2) -> Option<(String, Rect)> {
    control(app, ctx, size, "sidebar")
}

/// A control by a part of its name, which it has without a text as well.
pub fn control(app: &mut App, ctx: &Context, size: Vec2, part: &str) -> Option<(String, Rect)> {
    ctx.enable_accesskit();
    frame_at(app, ctx, size, vec![]);
    let output = frame_at(app, ctx, size, vec![]);
    let tree = output.platform_output.accesskit_update.unwrap();
    tree.nodes.into_iter().find_map(|(_, node)| {
        let name = node.label()?;
        let area = node.bounds()?;
        name.contains(part).then(|| {
            let corner = |x: f64, y: f64| Pos2::new(x as f32, y as f32);
            let area = Rect::from_min_max(corner(area.x0, area.y0), corner(area.x1, area.y1));
            (name.to_owned(), area / ctx.pixels_per_point())
        })
    })
}

fn press_b(app: &mut App, ctx: &Context, size: Vec2, repeat: bool) {
    let place = PLACES.find('B').unwrap();
    let press = report(0, place, false, command());
    let Input::Key {
        key,
        physical_key,
        modifiers,
        ..
    } = press
    else {
        unreachable!()
    };
    let mut events = vec![press];
    if !repeat {
        events.push(Input::Key {
            key,
            physical_key,
            pressed: false,
            repeat: false,
            modifiers,
        });
    }
    frame_at(app, ctx, size, events);
}

#[test]
fn the_sidebar_collapses_with_its_button_and_its_key() {
    let w = Workspace::new("sidebar");
    let ctx = test_context();
    let mut app = w.app();
    let names = |app: &mut App| {
        let shown = texts(frame(app, &ctx, vec![]));
        ["Modelshot", "Search…", "Schedule"].map(|name| shown.iter().any(|text| text == name))
    };
    let search = |app: &mut App| control(app, &ctx, WINDOW, "Search…").unwrap().1;
    assert_eq!(names(&mut app), [true; 3]);
    let beside = search(&mut app);
    let (name, area) = toggle(&mut app, &ctx, WINDOW).unwrap();
    assert!(name.starts_with("Collapse sidebar  ("), "{name}");
    assert!(name.contains('B'), "{name}");
    assert!(area.right() < SIDEBAR_WIDTH);
    press_at(&mut app, &ctx, WINDOW, area.center());
    assert_eq!(app.interface.sidebar, Sidebar::Compact);
    assert!(app.rail(&ctx));
    assert_eq!(names(&mut app), [false; 3]);
    let icon = search(&mut app);
    assert!(icon.width() < beside.width());
    assert_eq!(icon.y_range(), beside.y_range(), "nothing moved up or down");
    assert_eq!(app.page, Page::Home);

    let (name, area) = toggle(&mut app, &ctx, WINDOW).unwrap();
    assert!(name.starts_with("Expand sidebar  ("), "{name}");
    assert!(area.right() < RAIL_WIDTH);
    press_at(&mut app, &ctx, WINDOW, area.center());
    assert_eq!(app.interface.sidebar, Sidebar::Automatic);
    assert_eq!(names(&mut app), [true; 3]);
    assert_eq!(search(&mut app), beside);

    // Held down, the key counts once.
    for _ in 0..4 {
        press_b(&mut app, &ctx, WINDOW, true);
    }
    assert_eq!(app.interface.sidebar, Sidebar::Compact);
    press_b(&mut app, &ctx, WINDOW, false);
    press_b(&mut app, &ctx, WINDOW, false);
    assert_eq!(app.interface.sidebar, Sidebar::Automatic);
    // Also when a slow frame brings the press and its first repeat together.
    let place = PLACES.find('B').unwrap();
    let mut events: Vec<_> = (0..3)
        .map(|_| report(0, place, false, on_a_mac()))
        .collect();
    if let Input::Key { pressed, .. } = &mut events[2] {
        *pressed = false;
    }
    frame(&mut app, &ctx, events.clone());
    assert_eq!(app.interface.sidebar, Sidebar::Compact);
    frame(&mut app, &ctx, events);
    assert_eq!(app.interface.sidebar, Sidebar::Automatic);

    // With the keyboard on the button, it stays there for the way back.
    let (_, area) = toggle(&mut app, &ctx, WINDOW).unwrap();
    key(&mut app, &ctx, Key::Tab);
    for sidebar in [Sidebar::Compact, Sidebar::Automatic] {
        let focused = ctx.memory(|m| m.focused()).expect("a control");
        let at = ctx.read_response(focused).unwrap().rect;
        assert_eq!(at.center().y, area.center().y, "the first control");
        key(&mut app, &ctx, Key::Space);
        frame(&mut app, &ctx, vec![]);
        assert_eq!(app.interface.sidebar, sidebar);
    }

    // A field keeps the cursor, although the form beside it gets wider.
    app.navigate(Page::New);
    app.editor.provider = Provider::Ollama;
    app.editor.name.clear();
    frame(&mut app, &ctx, vec![]);
    while !ctx.text_edit_focused() {
        key(&mut app, &ctx, Key::Tab);
    }
    for letter in ["a", "b", "c"] {
        frame(&mut app, &ctx, vec![Input::Text(letter.into())]);
        press_b(&mut app, &ctx, WINDOW, false);
        frame(&mut app, &ctx, vec![]);
    }
    assert_eq!(app.editor.name, "abc");
    press_b(&mut app, &ctx, WINDOW, false);
    assert_eq!(app.interface.sidebar, Sidebar::Automatic);

    // The open snapshot is in both sidebars, and the cursor stays on it.
    app.perform(Action::Demo).unwrap();
    app.navigate(Page::Snapshots);
    frame(&mut app, &ctx, vec![]);
    let recent = app.current.as_ref().unwrap().entry.id.clone();
    let recent = Id::unique(("recent", &recent));
    let on_it = |ctx: &Context| {
        let focused = ctx.memory(|m| m.focused());
        let control = focused.and_then(|id| ctx.read_response(id));
        control.is_some_and(|control| {
            let line = ctx.read_response(recent).map(|line| line.rect);
            line.is_some_and(|line| line.contains(control.rect.center()))
        })
    };
    for _ in 0..40 {
        if !on_it(&ctx) {
            key(&mut app, &ctx, Key::Tab);
            frame(&mut app, &ctx, vec![]);
        }
    }
    for sidebar in [Sidebar::Compact, Sidebar::Automatic] {
        assert!(on_it(&ctx), "before {sidebar:?}");
        press_b(&mut app, &ctx, WINDOW, false);
        frame(&mut app, &ctx, vec![]);
        assert_eq!(app.interface.sidebar, sidebar);
        assert!(on_it(&ctx), "{sidebar:?}");
    }

    // The search has it too, by the name of what it does.
    for (query, sidebar) in [
        ("collapse", Sidebar::Compact),
        ("expand", Sidebar::Automatic),
    ] {
        app.shell.jump = Some(overlay::Jump::new(query));
        frame(&mut app, &ctx, vec![]);
        key(&mut app, &ctx, Key::Enter);
        frame(&mut app, &ctx, vec![]);
        assert_eq!(app.interface.sidebar, sidebar, "{query}");
    }
}

#[test]
fn a_sidebar_without_room_says_what_it_needs() {
    let w = Workspace::new("squeezed");
    let ctx = test_context();
    let mut app = w.app();
    let narrow = vec2(RAIL_BELOW - 1., 640.);
    assert!(toggle(&mut app, &ctx, narrow).is_none());
    let said = |app: &App| app.status.as_ref().map(|(text, _)| text.clone());
    press_b(&mut app, &ctx, narrow, false);
    let note = said(&app).unwrap();
    assert!(note.starts_with("Widen the window"), "{note}");
    // Nothing changed out of sight, and the note goes once there is room.
    assert_eq!(app.interface.sidebar, Sidebar::Automatic);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(said(&app), None);

    // The manual beside the page takes the room as well.
    key(&mut app, &ctx, Key::F1);
    assert!(app.rail(&ctx));
    press_b(&mut app, &ctx, WINDOW, false);
    let note = said(&app).unwrap();
    assert!(note.starts_with("Close the manual"), "{note}");
    app.close_book(&ctx);
    frame(&mut app, &ctx, vec![]);
    assert_eq!(said(&app), None);
    assert!(!app.rail(&ctx));

    // What the note asks for is enough, also after the sidebar was collapsed.
    app.interface.sidebar = Sidebar::Compact;
    press_b(&mut app, &ctx, narrow, false);
    assert!(said(&app).unwrap().starts_with("Widen the window"));
    frame(&mut app, &ctx, vec![]);
    assert!(!app.rail(&ctx));

    // A failure stays until somebody has read it.
    app.status = Some(("The run was not saved.".into(), true));
    press_b(&mut app, &ctx, narrow, false);
    assert_eq!(said(&app).unwrap(), "The run was not saved.");

    // Another message is not taken away with it.
    app.status = Some(("Schedule stopped.".into(), false));
    press_b(&mut app, &ctx, WINDOW, false);
    assert_eq!(app.interface.sidebar, Sidebar::Compact);
    assert_eq!(said(&app).unwrap(), "Schedule stopped.");
}

#[test]
fn the_sidebar_collapses_during_a_run_but_not_below_a_dialog() {
    let w = Workspace::new("sidebar-run");
    let ctx = test_context();
    let mut app = w.app();
    let (_tx, events) = mpsc::channel();
    app.job = Some(Job {
        events,
        cancel: Arc::new(false.into()),
        provider: Provider::Mock,
        scheduled: false,
        progress: 1,
        total: 12,
        waiting: None,
        base: None,
    });
    press_b(&mut app, &ctx, WINDOW, false);
    assert_eq!(app.interface.sidebar, Sidebar::Compact);
    let (_, area) = toggle(&mut app, &ctx, WINDOW).unwrap();
    press_at(&mut app, &ctx, WINDOW, area.center());
    assert_eq!(app.interface.sidebar, Sidebar::Automatic);
    // Every other shortcut waits.
    for key in [Key::N, Key::Num2, Key::O, Key::K, Key::Comma, Key::Slash] {
        shortcut(&mut app, &ctx, key);
    }
    assert_eq!(app.page, Page::Home);
    assert!(app.picker.is_none() && app.shell.jump.is_none() && app.shell.dialog.is_none());
    app.job = None;
    app.shell.dialog = Some(overlay::Dialog::Keys);
    press_b(&mut app, &ctx, WINDOW, false);
    assert_eq!(app.interface.sidebar, Sidebar::Automatic);
}
