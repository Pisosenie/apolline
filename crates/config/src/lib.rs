mod diagnostic;
mod dock;
mod edit;
mod pieces;
mod plugin;
mod read;
mod theme;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use apolline_theme::{ACCENTS, Palette, Rgba, Scheme, palettes};
pub use diagnostic::Diagnostic;
pub use dock::Dock;
pub use edit::Editor;
pub use pieces::{Piece, TrayItem};
pub use plugin::{Kind, Plugin, Plugins, Setting, Source, Tile, env_name, valid_name};
pub use theme::{Pieces, Theme};

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub mode: Option<String>,
    // "ru", "en" or none for the system's.
    pub language: Option<String>,
    // Look once a day whether a newer Apolline is out, and say so once.
    pub check_updates: bool,
    pub colors: Colors,
    pub panel: Panel,
    pub clock: Clock,
    pub launcher: Launcher,
    pub theme: Option<About>,
    pub desktop: Desktop,
    pub layout: Layout,
    pub bar: Bar,
    pub dock: Dock,
    pub keyboard: Keyboard,
    pub touchpad: Option<Touchpad>,
    pub mouse: Option<Mouse>,
    pub alerts: Alerts,
    pub night: Night,
    pub style: Styles,
    pub shortcuts: Shortcuts,
    pub lock: Lock,
    pub idle: Idle,
    pub apps: Apps,
    // The terminal Mod+T opens and terminal apps run in, as a command.
    pub terminal: String,
    pub windows: Windows,
    // Keys of yours that work in every mode.
    pub keys: Vec<(String, KeyAction)>,
    pub rules: Vec<Rule>,
    pub displays: Vec<Display>,
    pub modules: Vec<Module>,
    pub templates: Vec<Template>,
    pub pinned: Vec<String>,
    pub weather: Option<String>,
    // Where the clock's calendar gets its events.
    pub calendars: Vec<Calendar>,
    pub modes: Vec<ModeSettings>,
    pub plugins: Plugins,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Windows {
    pub width: Option<Width>,
    pub presets: Option<Vec<Width>>,
    pub center: Option<Center>,
    pub center_lone: bool,
    pub focus_follows_mouse: bool,
    pub warp_mouse: bool,
    pub opacity: Option<f32>,
    pub inactive_opacity: Option<f32>,
    pub animations: Option<f32>,
    pub motion: Option<Motion>,
    pub appear: Option<Appear>,
    pub blur: Option<Blur>,
    pub switcher: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blur {
    Wallpaper,
    All,
}

impl Blur {
    pub const ALL: [Blur; 2] = [Blur::Wallpaper, Blur::All];

    pub fn key(self) -> &'static str {
        match self {
            Blur::Wallpaper => "wallpaper",
            Blur::All => "all",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Motion {
    Snappy,
    Smooth,
    Bouncy,
}

impl Motion {
    pub const ALL: [Motion; 3] = [Motion::Snappy, Motion::Smooth, Motion::Bouncy];

    pub fn key(self) -> &'static str {
        match self {
            Motion::Snappy => "snappy",
            Motion::Smooth => "smooth",
            Motion::Bouncy => "bouncy",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appear {
    Pop,
    Slide,
    Fade,
}

impl Appear {
    pub const ALL: [Appear; 3] = [Appear::Pop, Appear::Slide, Appear::Fade];

    pub fn key(self) -> &'static str {
        match self {
            Appear::Pop => "pop",
            Appear::Slide => "slide",
            Appear::Fade => "fade",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Width {
    Third,
    Half,
    TwoThirds,
    ThreeQuarters,
    Full,
}

impl Width {
    pub const ALL: [Width; 5] = [
        Width::Third,
        Width::Half,
        Width::TwoThirds,
        Width::ThreeQuarters,
        Width::Full,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Width::Third => "1/3",
            Width::Half => "1/2",
            Width::TwoThirds => "2/3",
            Width::ThreeQuarters => "3/4",
            Width::Full => "full",
        }
    }

    pub fn proportion(self) -> f32 {
        match self {
            Width::Third => 1.0 / 3.0,
            Width::Half => 0.5,
            Width::TwoThirds => 2.0 / 3.0,
            Width::ThreeQuarters => 0.75,
            Width::Full => 1.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Center {
    Never,
    Overflow,
    Always,
}

impl Center {
    pub const ALL: [Center; 3] = [Center::Never, Center::Overflow, Center::Always];

    pub fn key(self) -> &'static str {
        match self {
            Center::Never => "never",
            Center::Overflow => "overflow",
            Center::Always => "always",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Surface {
    pub radius: Option<u16>,
    pub opacity: Option<f32>,
    pub size: Option<f32>,
    pub font: Option<FontName>,
}

// A font family by name, kept once for the life of the program: the renderer wants names that
// last, and a config read again and again names the same few.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FontName(&'static str);

impl FontName {
    pub fn new(name: &str) -> FontName {
        static KNOWN: std::sync::Mutex<Vec<&'static str>> = std::sync::Mutex::new(Vec::new());
        let name = name.trim();
        let Ok(mut known) = KNOWN.lock() else {
            return FontName(Box::leak(name.to_owned().into_boxed_str()));
        };
        if let Some(kept) = known.iter().find(|kept| **kept == name) {
            return FontName(kept);
        }
        let kept: &'static str = Box::leak(name.to_owned().into_boxed_str());
        known.push(kept);
        FontName(kept)
    }

    pub fn name(self) -> &'static str {
        self.0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Styles {
    pub launcher: Surface,
    pub panel: Surface,
    // The bar's glass is [bar] opacity; here its size and corners.
    pub bar: Surface,
    pub cards: Surface,
    pub osd: Surface,
    // The dock's glass: its corners and opacity; its size is [dock] size.
    pub dock: Surface,
    pub grid: bool,
}

// A place on the screen for something that isn't in a corner only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Center,
    Corner(Corner),
}

impl Spot {
    pub fn named(name: &str) -> Option<Spot> {
        if name == "center" {
            return Some(Spot::Center);
        }
        Corner::ALL
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, corner)| Spot::Corner(*corner))
    }

    pub fn key(self) -> &'static str {
        match self {
            Spot::Center => "center",
            Spot::Corner(corner) => corner.key(),
        }
    }
}

// Where notification cards come up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Corner {
    #[default]
    TopRight,
    Top,
    TopLeft,
    BottomRight,
    Bottom,
    BottomLeft,
}

impl Corner {
    pub const ALL: [(&'static str, Corner); 6] = [
        ("top-left", Corner::TopLeft),
        ("top", Corner::Top),
        ("top-right", Corner::TopRight),
        ("bottom-left", Corner::BottomLeft),
        ("bottom", Corner::Bottom),
        ("bottom-right", Corner::BottomRight),
    ];

    pub fn key(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(_, corner)| *corner == self)
            .map_or("top-right", |(key, _)| key)
    }

    pub fn bottom(self) -> bool {
        matches!(
            self,
            Corner::BottomRight | Corner::Bottom | Corner::BottomLeft
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Night {
    pub hours: Option<(u16, u16)>,
    pub temperature: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Apps {
    pub colors: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Module {
    // What [bar] left, center and right call it, to place it on its own.
    pub name: Option<String>,
    pub command: String,
    pub every: Option<u32>,
    pub click: Option<String>,
    pub right_click: Option<String>,
    pub middle_click: Option<String>,
    pub scroll_up: Option<String>,
    pub scroll_down: Option<String>,
    // The plugin it comes from, whose folder and settings its commands run with.
    pub plugin: Option<String>,
}

// A file of yours with {{accent}}, {{background}} and the like, filled in from the palette and
// written where an app reads its colors, whenever they change.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Template {
    pub from: String,
    pub to: String,
    // A command to run after it's written, so the app picks it up.
    pub after: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Calendar {
    // A file, or an https or webcal link.
    Ics(String),
    // A CalDAV collection. Its password is kept in the Secret Service, never in this file.
    CalDav { url: String, user: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Display {
    pub name: String,
    pub mode: Option<String>,
    pub scale: Option<f64>,
    pub transform: Option<String>,
    pub position: Option<(i32, i32)>,
    pub vrr: Option<bool>,
    // The main screen: niri focuses it at login and games open on it.
    pub main: bool,
}

pub const TRANSFORMS: [&str; 8] = [
    "normal",
    "90",
    "180",
    "270",
    "flipped",
    "flipped-90",
    "flipped-180",
    "flipped-270",
];

// What a key of yours does: a command, or one of niri's own actions with its arguments and
// properties, written the way niri's config writes them, without the quotes ("focus-workspace 3",
// "set-column-width +10%", "move-column-to-workspace 2 focus=false").
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyAction {
    Run(String),
    Niri(String),
}

impl KeyAction {
    // An action's name and plain arguments, spaced once; None for anything else.
    pub fn niri(text: &str) -> Option<Self> {
        let mut words = text.split_whitespace();
        let name = words.next()?;
        let named = name.starts_with(|c: char| c.is_ascii_lowercase())
            && name.chars().all(|c| c.is_ascii_lowercase() || c == '-');
        let plain = |word: &str| {
            word.chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-%._=".contains(c))
        };
        let args: Vec<&str> = words.collect();
        (named && args.iter().all(|word| plain(word))).then(|| {
            Self::Niri(
                std::iter::once(name)
                    .chain(args)
                    .collect::<Vec<_>>()
                    .join(" "),
            )
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rule {
    pub app: String,
    pub floating: Option<bool>,
    pub width: Option<Width>,
    pub opacity: Option<f32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Desktop {
    // A big clock with the date on the wallpaper, and where.
    pub clock: Option<Spot>,
    pub wallpaper: String,
    pub accent: Accent,
    // A named palette, or "wallpaper" / "wallpaper-light" for one made from the wallpaper's color.
    pub palette: String,
    pub theme: Option<String>,
    pub folders: Vec<String>,
    pub rotate: u32,
    pub shuffle: bool,
    pub outputs: Vec<(String, String)>,
    pub cursor: Option<String>,
    pub cursor_size: Option<u16>,
    pub icons: Option<String>,
    pub font: Option<String>,
    pub gtk: Option<String>,
    // Lines under the desktop clock: the weather, today's events, what's playing, or a named
    // [[module]].
    pub widgets: Vec<String>,
}

// The wallpaper's name when another program draws it (apolline-wall, swww, hyprpaper): the shell
// draws only the clock and widgets, over it.
pub const NO_WALLPAPER: &str = "none";

impl Desktop {
    pub const WIDGETS: [&'static str; 3] = ["weather", "agenda", "media"];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub gaps: u16,
    pub radius: u16,
    pub borders: bool,
    pub border_width: u16,
    pub gradient: bool,
    pub shadows: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bar {
    pub workspaces: Workspaces,
    pub seconds: bool,
    pub date: bool,
    pub battery_percent: bool,
    pub position: Edge,
    pub floating: bool,
    // Out of the way until the pointer reaches the screen edge, over windows rather than beside.
    pub autohide: bool,
    pub shape: Shape,
    pub opacity: f32,
    pub blur: bool,
    pub stats: Stats,
    pub left: Vec<Piece>,
    pub center: Vec<Piece>,
    pub right: Vec<Piece>,
    pub tray: Vec<TrayItem>,
    // The screens with a bar, by name; none given is every screen.
    pub screens: Option<Vec<String>>,
    // Screens without a bar, by name; what Settings writes, so a monitor plugged in later gets one.
    pub skip: Vec<String>,
    // A screen's own pieces from [bar."DP-1"], everything else as on the others.
    pub per_screen: Vec<(String, Bar)>,
}

impl Bar {
    // Whether a piece is placed anywhere on a bar, any screen's.
    pub fn has(&self, piece: &Piece) -> bool {
        [&self.left, &self.center, &self.right]
            .into_iter()
            .any(|side| side.contains(piece))
            || self.per_screen.iter().any(|(_, bar)| bar.has(piece))
    }

    // The bar as a screen has it.
    pub fn on(&self, output: Option<&str>) -> &Bar {
        output
            .and_then(|name| self.per_screen.iter().find(|(screen, _)| screen == name))
            .map_or(self, |(_, bar)| bar)
    }

    pub fn shown_on(&self, output: Option<&str>) -> bool {
        match (&self.screens, output) {
            (_, Some(name)) if self.skip.iter().any(|screen| screen == name) => false,
            (Some(screens), Some(name)) => screens.iter().any(|screen| screen == name),
            _ => true,
        }
    }
}

// What the bar shows of the machine itself.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub cpu: bool,
    pub memory: bool,
    pub gpu: bool,
    pub temperature: bool,
}

impl Stats {
    pub const ALL: [&'static str; 4] = ["cpu", "memory", "gpu", "temperature"];

    pub fn any(self) -> bool {
        self.cpu || self.memory || self.gpu || self.temperature
    }

    pub fn names(self) -> Vec<String> {
        Self::ALL
            .iter()
            .zip([self.cpu, self.memory, self.gpu, self.temperature])
            .filter(|(_, on)| *on)
            .map(|(name, _)| (*name).to_owned())
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

impl Edge {
    pub const ALL: [(&'static str, Edge); 4] = [
        ("top", Edge::Top),
        ("bottom", Edge::Bottom),
        ("left", Edge::Left),
        ("right", Edge::Right),
    ];

    pub fn key(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(_, edge)| *edge == self)
            .map_or("top", |(key, _)| key)
    }

    // Down the side of the screen, so the bar is a column.
    pub fn vertical(self) -> bool {
        matches!(self, Edge::Left | Edge::Right)
    }
}

// What the launcher looks through, and where it searches the web when nothing else answers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Launcher {
    pub finds: Vec<String>,
    // A link with {query} in it.
    pub web: Option<String>,
}

impl Launcher {
    pub const FINDS: [&str; 9] = [
        "apps",
        "windows",
        "modes",
        "actions",
        "calculator",
        "files",
        "emoji",
        "run",
        "web",
    ];

    pub fn finds(&self, what: &str) -> bool {
        self.finds.iter().any(|f| f == what)
    }
}

impl Default for Launcher {
    fn default() -> Self {
        Self {
            finds: Self::FINDS.iter().map(|f| (*f).to_owned()).collect(),
            web: None,
        }
    }
}

// How times and dates read, as strftime: "%-I:%M %p" for twelve hours, "%A %-d" for a long date.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Clock {
    pub time: Option<String>,
    pub date: Option<String>,
}

impl Clock {
    pub fn time(&self, seconds: bool) -> &str {
        self.time
            .as_deref()
            .unwrap_or(if seconds { "%H:%M:%S" } else { "%H:%M" })
    }

    pub fn date(&self) -> &str {
        self.date.as_deref().unwrap_or("%a %-d %b")
    }

    // Hours on a twelve-hour dial, for clocks that show hours on their own.
    pub fn hours(&self) -> &'static str {
        let twelve = self.time.as_deref().is_some_and(|t| {
            ["%I", "%-I", "%l", "%p", "%P", "%r"]
                .iter()
                .any(|s| t.contains(s))
        });
        if twelve { "%-I" } else { "%H" }
    }

    // Whether chrono can read it; a bad one would fail only when drawn.
    pub fn readable(format: &str) -> bool {
        !chrono::format::StrftimeItems::new(format)
            .any(|item| matches!(item, chrono::format::Item::Error))
    }
}

// What quick settings shows, in order: its tiles, its sliders, and its parts top to bottom.
// Whatever is left out of a list isn't shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Panel {
    pub tiles: Vec<String>,
    pub sliders: Vec<String>,
    pub parts: Vec<String>,
    // The words of what's playing, line by line, looked up on lrclib.net by title and artist.
    pub lyrics: bool,
}

impl Panel {
    pub const TILES: [&str; 7] = [
        "wifi",
        "bluetooth",
        "quiet",
        "awake",
        "night",
        "power",
        "vpn",
    ];
    pub const SLIDERS: [&str; 5] = ["volume", "apps", "mic", "devices", "brightness"];
    pub const PARTS: [&str; 5] = ["tiles", "sliders", "modes", "player", "notifications"];
}

impl Default for Panel {
    fn default() -> Self {
        let all = |names: &[&str]| names.iter().map(|n| (*n).to_owned()).collect();
        Self {
            tiles: all(&Self::TILES),
            sliders: all(&Self::SLIDERS),
            parts: all(&Self::PARTS),
            lyrics: false,
        }
    }
}

// Colors of your own over the palette's, each role on its own; what's left out stays the palette's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Colors {
    pub ink: Option<Rgba>,
    pub panel: Option<Rgba>,
    pub surface: Option<Rgba>,
    pub window: Option<Rgba>,
    pub text: Option<Rgba>,
}

impl Colors {
    pub const ROLES: [&str; 5] = ["ink", "panel", "surface", "window", "text"];

    pub fn get(&self, role: &str) -> Option<Rgba> {
        match role {
            "ink" => self.ink,
            "panel" => self.panel,
            "surface" => self.surface,
            "window" => self.window,
            "text" => self.text,
            _ => None,
        }
    }

    pub fn get_mut(&mut self, role: &str) -> Option<&mut Option<Rgba>> {
        match role {
            "ink" => Some(&mut self.ink),
            "panel" => Some(&mut self.panel),
            "surface" => Some(&mut self.surface),
            "window" => Some(&mut self.window),
            "text" => Some(&mut self.text),
            _ => None,
        }
    }

    // The palette with these in it. Glass keeps the palette's see-through, and dark text makes it
    // a light scheme, with lines and hovers drawn in black.
    pub fn over(self, palette: Scheme) -> Scheme {
        let own = |mine: Option<Rgba>, theirs: Rgba| mine.map_or(theirs, |c| c.alpha(theirs.a));
        let light = self
            .text
            .map_or(palette.light, |text| text.luminance() < 0.5);
        Scheme {
            light,
            ink: own(self.ink, palette.ink),
            panel: own(self.panel, palette.panel),
            surface: own(self.surface, palette.surface),
            window: own(self.window, palette.window),
            text: own(self.text, palette.text),
            overlay: if light {
                Rgba::hex(0x000000)
            } else {
                Rgba::hex(0xffffff)
            },
        }
    }
}

// One strip of glass, a pill for each side and the middle with the wallpaper between them, or
// everything in one pill in the middle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Bar,
    Islands,
    Pill,
}

impl Shape {
    pub fn key(self) -> &'static str {
        match self {
            Shape::Bar => "bar",
            Shape::Islands => "islands",
            Shape::Pill => "pill",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Workspaces {
    Dots,
    Numbers,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Keyboard {
    pub layouts: Vec<String>,
    pub switch: Option<Switch>,
    pub repeat_delay: Option<u16>,
    pub repeat_rate: Option<u16>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    AltShift,
    CtrlShift,
    SuperSpace,
    Caps,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touchpad {
    pub tap: bool,
    pub natural_scroll: bool,
    pub disable_while_typing: bool,
    pub speed: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouse {
    pub natural_scroll: bool,
    pub acceleration: bool,
    pub speed: f32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shortcuts {
    pub launcher: String,
    pub panel: String,
    pub switch: String,
    pub lock: String,
    pub clipboard: String,
    pub keys: String,
    pub replay: String,
    pub terminal: String,
    // Keeps niri's keys from leaving the window in front, a game say, until pressed again.
    pub stay: String,
    // The next keyboard layout; empty leaves switching to [keyboard] switch.
    pub layout: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shortcut {
    Launcher,
    Panel,
    Switch,
    Lock,
    Clipboard,
    Keys,
    Replay,
    Terminal,
    Layout,
    Stay,
}

impl Shortcut {
    pub const ALL: [Shortcut; 10] = [
        Shortcut::Terminal,
        Shortcut::Keys,
        Shortcut::Launcher,
        Shortcut::Panel,
        Shortcut::Clipboard,
        Shortcut::Switch,
        Shortcut::Lock,
        Shortcut::Replay,
        Shortcut::Stay,
        Shortcut::Layout,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Shortcut::Launcher => "launcher",
            Shortcut::Panel => "panel",
            Shortcut::Switch => "switch",
            Shortcut::Lock => "lock",
            Shortcut::Clipboard => "clipboard",
            Shortcut::Keys => "keys",
            Shortcut::Replay => "replay",
            Shortcut::Terminal => "terminal",
            Shortcut::Layout => "layout",
            Shortcut::Stay => "stay",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Idle {
    pub lock_after: u16,
    pub screen_off_after: u16,
    pub suspend_after: u16,
    // What [idle.battery] says instead while on battery.
    pub battery: IdleTimes,
}

// Minutes given in a table; what's left out is someone else's to say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IdleTimes {
    pub lock_after: Option<u16>,
    pub screen_off_after: Option<u16>,
    pub suspend_after: Option<u16>,
}

impl Idle {
    // The times that hold on battery: [idle.battery]'s where it has them, the usual ones else.
    pub fn on_battery(self) -> Idle {
        let battery = self.battery;
        Idle {
            lock_after: battery.lock_after.unwrap_or(self.lock_after),
            screen_off_after: battery.screen_off_after.unwrap_or(self.screen_off_after),
            suspend_after: battery.suspend_after.unwrap_or(self.suspend_after),
            battery,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lock {
    pub before_sleep: bool,
    pub show_media: bool,
    pub show_weather: bool,
    pub show_next: bool,
    // How many notifications wait, without what they say.
    pub show_count: bool,
    pub fingerprint: bool,
    // The clock and the password in the bottom left, or both in the middle.
    pub centered: bool,
    pub blur: bool,
    // A wallpaper of its own; without one it shows the desktop's.
    pub wallpaper: Option<String>,
}

impl Shortcuts {
    pub fn get(&self, shortcut: Shortcut) -> &str {
        match shortcut {
            Shortcut::Launcher => &self.launcher,
            Shortcut::Panel => &self.panel,
            Shortcut::Switch => &self.switch,
            Shortcut::Lock => &self.lock,
            Shortcut::Clipboard => &self.clipboard,
            Shortcut::Keys => &self.keys,
            Shortcut::Replay => &self.replay,
            Shortcut::Terminal => &self.terminal,
            Shortcut::Layout => &self.layout,
            Shortcut::Stay => &self.stay,
        }
    }

    pub fn get_mut(&mut self, shortcut: Shortcut) -> &mut String {
        match shortcut {
            Shortcut::Launcher => &mut self.launcher,
            Shortcut::Panel => &mut self.panel,
            Shortcut::Switch => &mut self.switch,
            Shortcut::Lock => &mut self.lock,
            Shortcut::Clipboard => &mut self.clipboard,
            Shortcut::Keys => &mut self.keys,
            Shortcut::Replay => &mut self.replay,
            Shortcut::Terminal => &mut self.terminal,
            Shortcut::Layout => &mut self.layout,
            Shortcut::Stay => &mut self.stay,
        }
    }
}

impl Default for Shortcuts {
    fn default() -> Self {
        Self {
            launcher: "Mod+A".into(),
            panel: "Mod+S".into(),
            switch: "Mod+Shift+M".into(),
            lock: "Super+Alt+L".into(),
            clipboard: "Mod+Alt+V".into(),
            keys: "Mod+Slash".into(),
            replay: "Mod+Alt+R".into(),
            terminal: "Mod+T".into(),
            stay: "Mod+Shift+G".into(),
            layout: String::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Alerts {
    pub position: Corner,
    pub do_not_disturb: bool,
    pub seconds: u16,
    pub mute: Vec<String>,
    pub always: Vec<String>,
    // Shown without a sound.
    pub silent: Vec<String>,
    // How many cards show at once, and how wide they are.
    pub cards: u16,
    pub width: u16,
    pub sound: Sound,
    // Do not disturb on its own between these minutes of the day, like 23:00-07:00.
    pub quiet_hours: Option<(u16, u16)>,
    // The history outlives the shell and the session, kept on disk.
    pub keep: bool,
}

// What a card makes heard when it shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Sound {
    #[default]
    Off,
    // The sound theme's, or the one the app asks for.
    Theme,
    File(String),
}

impl Alerts {
    pub fn muted(&self, app: &str) -> bool {
        self.mute.iter().any(|name| name.eq_ignore_ascii_case(app))
    }

    pub fn silent(&self, app: &str) -> bool {
        self.silent
            .iter()
            .any(|name| name.eq_ignore_ascii_case(app))
    }

    pub fn always(&self, app: &str) -> bool {
        self.always
            .iter()
            .any(|name| name.eq_ignore_ascii_case(app))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ModeSettings {
    pub name: String,
    pub icon: String,
    pub wallpaper: Option<String>,
    pub accent: Option<Accent>,
    pub notifications: Notifications,
    pub open: Vec<String>,
    pub performance: bool,
    pub keep_awake: bool,
    pub keys: Vec<(String, String)>,
    pub when: Vec<Trigger>,
    pub theme: Option<String>,
    // Seconds of the screen kept while the mode is on, for `apolline replay` to save; 0 is off.
    pub replay: u16,
    // Where the mode puts windows when it comes on.
    pub windows: Vec<Placed>,
}

// A window a mode puts in its place, found by its app id and, given one, a piece of its title;
// `run` starts it when it isn't open. Windows given the same screen, workspace and column share
// that column, top to bottom in this order.
#[derive(Clone, Debug, PartialEq)]
pub struct Placed {
    pub app: String,
    pub title: Option<String>,
    pub run: Option<String>,
    // A screen by name; none is the focused one.
    pub screen: Option<String>,
    // Both counted from 1.
    pub workspace: u8,
    pub column: u16,
    // The column's width in percent of the screen.
    pub width: Option<u8>,
}

impl Placed {
    pub const WIDTHS: std::ops::RangeInclusive<u16> = 5..=100;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trigger {
    Game,
    Battery,
    Hours { from: u16, until: u16 },
    Monitor(String),
}

impl Trigger {
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        match text {
            "game" => return Some(Trigger::Game),
            "battery" => return Some(Trigger::Battery),
            _ => {}
        }
        if let Some(name) = text.strip_prefix("monitor ") {
            let name = name.trim();
            return (!name.is_empty()).then(|| Trigger::Monitor(name.to_owned()));
        }
        let (from, until) = text.split_once('-')?;
        Some(Trigger::Hours {
            from: minutes(from)?,
            until: minutes(until)?,
        })
    }

    pub fn text(&self) -> String {
        match self {
            Trigger::Game => "game".into(),
            Trigger::Battery => "battery".into(),
            Trigger::Hours { from, until } => format!("{}-{}", clock(*from), clock(*until)),
            Trigger::Monitor(name) => format!("monitor {name}"),
        }
    }

    pub fn covers(from: u16, until: u16, now: u16) -> bool {
        if from <= until {
            (from..until).contains(&now)
        } else {
            now >= from || now < until
        }
    }
}

fn minutes(text: &str) -> Option<u16> {
    let (h, m) = text.trim().split_once(':')?;
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

pub fn clock(minutes: u16) -> String {
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

pub const TEMPLATES: [&str; 5] = ["Work", "Play", "Evening", "Focus", "Presentation"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Accent {
    Auto,
    Fixed(Rgba),
    // The one the palette is known for.
    Palette,
}

pub const WALLPAPER_PALETTES: [&str; 2] = ["wallpaper", "wallpaper-light"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notifications {
    All,
    Mentions,
    Hold,
}

impl Config {
    pub fn parse(src: &str) -> (Self, Vec<Diagnostic>) {
        read::document(src, None)
    }

    // Read knowing which plugins are installed, so their names are checked too.
    pub fn parse_with(src: &str, plugins: &[Plugin]) -> (Self, Vec<Diagnostic>) {
        read::document(src, Some(plugins))
    }

    pub fn load(path: &Path) -> (Self, Vec<Diagnostic>) {
        Self::load_from(path, None)
    }

    pub fn load_with(path: &Path, plugins: &[Plugin]) -> (Self, Vec<Diagnostic>) {
        Self::load_from(path, Some(plugins))
    }

    fn load_from(path: &Path, plugins: Option<&[Plugin]>) -> (Self, Vec<Diagnostic>) {
        match std::fs::read_to_string(path) {
            Ok(src) => read::document(&src, plugins),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => (Self::default(), Vec::new()),
            Err(err) => (
                Self::default(),
                vec![Diagnostic::new(
                    0,
                    format!("could not read the file: {err}"),
                )],
            ),
        }
    }

    pub fn find(&self, key: &str) -> Option<usize> {
        let key = slug(key);
        self.modes.iter().position(|mode| mode.key() == key)
    }

    pub fn start(&self) -> Option<usize> {
        self.mode.as_deref().and_then(|key| self.find(key))
    }

    pub fn wallpaper(&self, mode: Option<usize>) -> &str {
        mode.and_then(|i| self.modes.get(i))
            .and_then(|m| m.wallpaper.as_deref())
            .unwrap_or(&self.desktop.wallpaper)
    }

    // What the lock screen shows: its own wallpaper, or the desktop's in that mode.
    pub fn lock_wallpaper(&self, mode: Option<usize>) -> &str {
        self.lock
            .wallpaper
            .as_deref()
            .unwrap_or_else(|| self.wallpaper(mode))
    }

    pub fn palette(&self, mode: Option<usize>) -> Palette {
        let accent = mode
            .and_then(|i| self.modes.get(i))
            .and_then(|m| m.accent)
            .unwrap_or(self.desktop.accent);
        let auto = || auto_accent(self.wallpaper(mode));
        Palette::new(match accent {
            Accent::Auto => auto(),
            Accent::Fixed(color) => color,
            Accent::Palette => palettes::named(&self.desktop.palette).map_or_else(auto, |(_, a)| a),
        })
    }

    // The colors to draw with: a named palette, or neutrals tinted with the wallpaper's color, and
    // your own [colors] over either.
    pub fn scheme(&self, mode: Option<usize>) -> Scheme {
        let palette = match self.desktop.palette.as_str() {
            "wallpaper" => palettes::tonal(auto_accent(self.wallpaper(mode)), false),
            "wallpaper-light" => palettes::tonal(auto_accent(self.wallpaper(mode)), true),
            name => palettes::named(name).map_or(Scheme::DARK, |(scheme, _)| scheme),
        };
        self.colors.over(palette)
    }

    pub fn notifications(&self, mode: Option<usize>) -> Notifications {
        mode.and_then(|i| self.modes.get(i))
            .map_or(Notifications::All, |m| m.notifications)
    }
}

static SEEN: RwLock<BTreeMap<String, Rgba>> = RwLock::new(BTreeMap::new());

pub fn remember_accent(wallpaper: &str, accent: Rgba) {
    if let Ok(mut seen) = SEEN.write() {
        seen.insert(wallpaper.to_owned(), accent);
    }
}

pub fn auto_accent(wallpaper: &str) -> Rgba {
    if let Some(accent) = SEEN
        .read()
        .ok()
        .and_then(|seen| seen.get(wallpaper).copied())
    {
        return accent;
    }
    match wallpaper {
        "ember.jpg" => ACCENTS[1],
        "night.jpg" => ACCENTS[2],
        _ => ACCENTS[0],
    }
}

pub fn slug(name: &str) -> String {
    name.trim()
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

impl Default for Config {
    fn default() -> Self {
        Self {
            mode: None,
            language: None,
            check_updates: true,
            colors: Colors::default(),
            panel: Panel::default(),
            clock: Clock::default(),
            launcher: Launcher::default(),
            theme: None,
            desktop: Desktop {
                widgets: Vec::new(),
                clock: None,
                wallpaper: "fog.jpg".into(),
                accent: Accent::Auto,
                palette: "dark".into(),
                theme: None,
                folders: Vec::new(),
                rotate: 0,
                shuffle: false,
                outputs: Vec::new(),
                cursor: None,
                cursor_size: None,
                icons: None,
                font: None,
                gtk: None,
            },
            layout: Layout {
                gaps: 10,
                radius: 12,
                borders: true,
                border_width: 1,
                gradient: false,
                shadows: true,
            },
            bar: Bar {
                workspaces: Workspaces::Dots,
                seconds: false,
                date: true,
                battery_percent: true,
                position: Edge::Top,
                floating: true,
                autohide: false,
                shape: Shape::Bar,
                opacity: 0.55,
                blur: false,
                stats: Stats::default(),
                left: Piece::left(),
                center: Piece::center(),
                right: Piece::right(),
                tray: TrayItem::all(),
                screens: None,
                skip: Vec::new(),
                per_screen: Vec::new(),
            },
            dock: Dock::default(),
            keyboard: Keyboard::default(),
            touchpad: None,
            mouse: None,
            alerts: Alerts {
                position: Corner::TopRight,
                do_not_disturb: false,
                seconds: 5,
                mute: Vec::new(),
                always: Vec::new(),
                silent: Vec::new(),
                cards: 3,
                width: 360,
                sound: Sound::Off,
                quiet_hours: None,
                keep: true,
            },
            shortcuts: Shortcuts::default(),
            lock: Lock {
                before_sleep: true,
                show_media: true,
                show_weather: true,
                show_next: true,
                show_count: true,
                fingerprint: false,
                centered: false,
                blur: false,
                wallpaper: None,
            },
            idle: Idle {
                lock_after: 5,
                screen_off_after: 10,
                suspend_after: 0,
                battery: IdleTimes::default(),
            },
            apps: Apps { colors: false },
            terminal: "vif".into(),
            style: Styles::default(),
            night: Night {
                hours: None,
                temperature: 4000,
            },
            windows: Windows {
                width: None,
                presets: None,
                center: None,
                center_lone: false,
                focus_follows_mouse: false,
                warp_mouse: false,
                opacity: None,
                inactive_opacity: None,
                animations: None,
                motion: None,
                appear: None,
                blur: None,
                switcher: true,
            },
            keys: Vec::new(),
            rules: Vec::new(),
            displays: Vec::new(),
            modules: Vec::new(),
            templates: Vec::new(),
            pinned: Vec::new(),
            weather: None,
            calendars: Vec::new(),
            modes: Vec::new(),
            plugins: Plugins::default(),
        }
    }
}

impl Switch {
    pub const ALL: [Switch; 4] = [
        Switch::AltShift,
        Switch::CtrlShift,
        Switch::SuperSpace,
        Switch::Caps,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Switch::AltShift => "alt-shift",
            Switch::CtrlShift => "ctrl-shift",
            Switch::SuperSpace => "super-space",
            Switch::Caps => "caps",
        }
    }

    pub fn xkb(self) -> &'static str {
        match self {
            Switch::AltShift => "grp:alt_shift_toggle",
            Switch::CtrlShift => "grp:ctrl_shift_toggle",
            Switch::SuperSpace => "grp:win_space_toggle",
            Switch::Caps => "grp:caps_toggle",
        }
    }
}

impl Default for Touchpad {
    fn default() -> Self {
        Self {
            tap: true,
            natural_scroll: true,
            disable_while_typing: true,
            speed: 0.0,
        }
    }
}

impl Default for Mouse {
    fn default() -> Self {
        Self {
            natural_scroll: false,
            acceleration: true,
            speed: 0.0,
        }
    }
}

impl ModeSettings {
    pub fn key(&self) -> String {
        slug(&self.name)
    }

    pub fn blank(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            icon: "sparkles".into(),
            wallpaper: None,
            accent: None,
            notifications: Notifications::All,
            open: Vec::new(),
            performance: false,
            keep_awake: false,
            keys: Vec::new(),
            when: Vec::new(),
            theme: None,
            replay: 0,
            windows: Vec::new(),
        }
    }

    pub fn template(name: &str) -> Self {
        let blank = Self::blank(name);
        let wallpaper = |w: &str| Some(w.to_owned());
        match slug(name).as_str() {
            "work" => Self {
                icon: "briefcase".into(),
                wallpaper: wallpaper("fog.jpg"),
                accent: Some(Accent::Auto),
                notifications: Notifications::Mentions,
                ..blank
            },
            "play" => Self {
                icon: "gamepad".into(),
                wallpaper: wallpaper("ember.jpg"),
                accent: Some(Accent::Auto),
                notifications: Notifications::Hold,
                open: vec!["steam".into()],
                performance: true,
                keep_awake: true,
                replay: 30,
                ..blank
            },
            "evening" => Self {
                icon: "moon".into(),
                wallpaper: wallpaper("night.jpg"),
                accent: Some(Accent::Auto),
                ..blank
            },
            "focus" => Self {
                icon: "target".into(),
                accent: Some(Accent::Fixed(ACCENTS[3])),
                notifications: Notifications::Hold,
                ..blank
            },
            "presentation" => Self {
                icon: "presentation".into(),
                accent: Some(Accent::Fixed(ACCENTS[4])),
                notifications: Notifications::Hold,
                keep_awake: true,
                ..blank
            },
            _ => blank,
        }
    }
}

// An XDG folder: the variable when it holds an absolute path, as the spec asks, otherwise its default
// under the home folder.
pub fn xdg_dir(variable: &str, default: &str) -> Option<PathBuf> {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(default)))
}

// What a theme file says of itself in [theme].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct About {
    pub name: String,
    pub author: Option<String>,
    // A Wallpaper Engine scene by its Workshop id, worn instead of the wallpaper when it's there.
    pub scene: Option<String>,
}

pub fn config_home() -> PathBuf {
    xdg_dir("XDG_CONFIG_HOME", ".config").unwrap_or_default()
}

pub fn default_path() -> PathBuf {
    config_home().join("apolline").join("config.toml")
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_mode_places_its_windows_and_writes_them_one_to_a_line() {
        let text = "[[mode]]\nname = \"Work\"\nwindows = [\n    { app = \"kitty\", run = \"kitty\", screen = \"DP-1\", workspace = 1, column = 1, width = 50 },\n    { app = \"firefox\", title = \"Mail\", column = 2 },\n    { app = \"\" },\n    { app = \"code\", width = 3 },\n]\n";
        let (config, problems) = super::Config::parse(text);
        assert_eq!(problems.len(), 2, "{problems:?}");
        let windows = &config.modes[0].windows;
        assert_eq!(windows.len(), 3);
        assert_eq!(windows[0].screen.as_deref(), Some("DP-1"));
        assert_eq!(windows[0].width, Some(50));
        assert_eq!(windows[1].title.as_deref(), Some("Mail"));
        assert_eq!((windows[1].workspace, windows[1].column), (1, 2));
        assert_eq!(windows[2].width, None, "3% is refused");

        let mut editor = super::Editor::parse("[[mode]]\nname = \"Work\"\n").unwrap();
        editor.set_mode_windows(0, &windows[..2]);
        let written = editor.text();
        assert!(
            written.contains("windows = [\n    { app = \"kitty\", run = \"kitty\", screen = \"DP-1\", workspace = 1, column = 1, width = 50 },\n"),
            "{written}"
        );
        let (again, problems) = super::Config::parse(&written);
        assert_eq!(problems, vec![]);
        assert_eq!(again.modes[0].windows, windows[..2]);
        editor.set_mode_windows(0, &[]);
        assert!(!editor.text().contains("windows"));
    }

    #[test]
    fn keys_take_commands_and_niri_actions_and_say_what_is_wrong() {
        let (config, problems) = super::Config::parse(
            "[keys]\n\"Mod+Return\" = \"kitty\"\n\"Mod+C\" = { niri = \"close-window\" }\n\"Mod+Ctrl+Right\" = { niri = \"set-column-width  +10%\" }\n\"Mod+B\" = { niri = \"spawn \\\"x\\\"\" }\n\"Hyper+?\" = \"y\"\n\"Mod+D\" = 3\n",
        );
        assert_eq!(
            config.keys,
            [
                (
                    "Mod+C".to_owned(),
                    super::KeyAction::Niri("close-window".into())
                ),
                (
                    "Mod+Ctrl+Right".to_owned(),
                    super::KeyAction::Niri("set-column-width +10%".into())
                ),
                (
                    "Mod+Return".to_owned(),
                    super::KeyAction::Run("kitty".into())
                ),
            ]
        );
        let lines: Vec<usize> = problems.iter().map(|p| p.line).collect();
        assert_eq!(lines, [5, 6, 7], "{problems:?}");
    }

    #[test]
    fn desktop_widgets_name_what_there_is() {
        let (config, problems) = super::Config::parse(
            "[desktop]\nclock = \"bottom-left\"\nwidgets = [\"weather\", \"agendas\", \"week\", \"media\"]\n\n[[module]]\nname = \"week\"\ncommand = \"date +%V\"\n",
        );
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].message.contains("agendas"), "{problems:?}");
        assert_eq!(config.desktop.widgets, ["weather", "week", "media"]);
    }

    #[test]
    fn a_module_answers_each_button_and_the_wheel() {
        let (config, problems) = super::Config::parse(
            "[[module]]\ncommand = \"vol.sh\"\nright_click = \"pavucontrol\"\nmiddle_click = \" \"\nscroll_up = \"vol.sh up\"\nscroll_down = \"vol.sh down\"\non-click = \"x\"\n",
        );
        assert_eq!(problems.len(), 1, "{problems:?}");
        let module = &config.modules[0];
        assert_eq!(module.right_click.as_deref(), Some("pavucontrol"));
        assert_eq!(module.middle_click, None);
        assert_eq!(
            (module.scroll_up.as_deref(), module.scroll_down.as_deref()),
            (Some("vol.sh up"), Some("vol.sh down"))
        );
    }

    #[test]
    fn quiet_hours_read_as_minutes_of_the_day() {
        let (config, problems) =
            super::Config::parse("[notifications]\nquiet_hours = \"23:00-07:30\"\n");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(config.alerts.quiet_hours, Some((23 * 60, 7 * 60 + 30)));
        let (_, problems) = super::Config::parse("[notifications]\nquiet_hours = \"late\"\n");
        assert_eq!(problems.len(), 1);
    }

    #[test]
    fn cards_come_in_your_number_width_and_sound() {
        let (config, problems) = super::Config::parse(
            "[notifications]\ncards = 5\nwidth = 420\nsound = \"~/ding.oga\"\n",
        );
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!((config.alerts.cards, config.alerts.width), (5, 420));
        assert_eq!(config.alerts.sound, super::Sound::File("~/ding.oga".into()));
        let (config, problems) =
            super::Config::parse("[notifications]\ncards = 40\nsound = true\n");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert_eq!(config.alerts.cards, 3);
        assert_eq!(config.alerts.sound, super::Sound::Theme);
    }

    #[test]
    fn the_launcher_looks_where_you_say() {
        let (config, problems) = super::Config::parse(
            "[launcher]\nfinds = [\"apps\", \"emoji\", \"weather\"]\nweb = \"https://www.startpage.com/do/search?q={query}\"\n",
        );
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(config.launcher.finds("emoji") && !config.launcher.finds("files"));
        assert!(config.launcher.web.is_some());
        let (_, problems) = super::Config::parse("[launcher]\nweb = \"https://example.com\"\n");
        assert_eq!(problems.len(), 1, "a link without {{query}}");
    }

    #[test]
    fn a_clock_reads_your_way_and_a_bad_format_is_caught_early() {
        let (config, problems) =
            super::Config::parse("[clock]\ntime = \"%-I:%M %p\"\ndate = \"%Q nonsense\"\n");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert_eq!(config.clock.time(true), "%-I:%M %p");
        assert_eq!(config.clock.date(), "%a %-d %b", "the bad one is left out");
        assert_eq!(config.clock.hours(), "%-I");
        assert_eq!(super::Clock::default().time(true), "%H:%M:%S");
        assert_eq!(super::Clock::default().hours(), "%H");
    }

    #[test]
    fn quick_settings_shows_what_you_list_in_your_order() {
        let (config, problems) = super::Config::parse(
            "[panel]\ntiles = [\"night\", \"wifi\", \"wfi\", \"wifi\"]\nparts = [\"notifications\", \"tiles\"]\n",
        );
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0]
                .hint
                .as_deref()
                .is_some_and(|h| h.contains("wifi"))
        );
        assert_eq!(config.panel.tiles, ["night", "wifi"]);
        assert_eq!(config.panel.parts, ["notifications", "tiles"]);
        assert_eq!(
            config.panel.sliders,
            super::Panel::default().sliders,
            "left alone"
        );
    }

    #[test]
    fn your_colors_go_over_any_palette() {
        let (config, problems) = super::Config::parse(
            "[desktop]\npalette = \"nord\"\n[colors]\nwindow = \"#fafafa\"\ntext = \"#202020\"\nsurface = \"nope\"\nglow = \"#ffffff\"\n",
        );
        assert_eq!(
            problems.len(),
            2,
            "a bad color and an unknown role: {problems:?}"
        );
        let nord = apolline_theme::palettes::named("nord").unwrap().0;
        let scheme = config.scheme(None);
        assert_eq!(scheme.window.to_hex(), "#fafafa");
        assert_eq!(scheme.text.to_hex(), "#202020");
        assert!(scheme.light, "dark text makes a light scheme");
        assert_eq!(scheme.overlay.to_hex(), "#000000");
        assert_eq!(
            scheme.surface, nord.surface,
            "what's left out stays the palette's"
        );
        assert_eq!(scheme.ink, nord.ink);
        let glass = super::Colors {
            panel: Some(apolline_theme::Rgba::hex(0x112233)),
            ..super::Colors::default()
        };
        assert_eq!(
            glass.over(nord).panel.a,
            nord.panel.a,
            "glass stays see-through"
        );
    }

    use super::*;

    #[test]
    fn the_bar_glass_lives_in_bar() {
        let (config, problems) =
            parse("[bar]\nopacity = 0.4\n\n[style.bar]\nopacity = 0.9\nradius = 4\n");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(config.bar.opacity, 0.4, "[bar] wins");
        assert_eq!(config.style.bar.opacity, None);
        assert_eq!(config.style.bar.radius, Some(4));
        let (config, _) = parse("[style.bar]\nopacity = 0.6\n\n[bar]\nposition = \"top\"\n");
        assert_eq!(config.bar.opacity, 0.6, "an old theme's word for it");
    }

    #[test]
    fn a_surface_can_have_its_own_font() {
        let (config, problems) = parse("[style.bar]\nfont = \"JetBrains Mono\"\n");
        assert!(problems.is_empty(), "{problems:?}");
        let font = config.style.bar.font.unwrap();
        assert_eq!(font.name(), "JetBrains Mono");
        assert!(
            std::ptr::eq(font.name(), FontName::new("JetBrains Mono").name()),
            "kept once"
        );
    }

    #[test]
    fn the_desktop_clock_goes_where_it_is_put() {
        let (config, problems) = parse("[desktop]\nclock = \"bottom-left\"\n");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(config.desktop.clock, Some(Spot::Corner(Corner::BottomLeft)));
        assert_eq!(
            parse("[desktop]\nclock = \"center\"\n").0.desktop.clock,
            Some(Spot::Center)
        );
        assert_eq!(parse("[desktop]\nclock = \"off\"\n").0.desktop.clock, None);
    }

    #[test]
    fn templates_need_somewhere_to_come_from_and_go() {
        let (config, problems) = parse(
            "[[template]]\nfrom = \"~/t/btop.theme\"\nto = \"~/.config/btop/themes/apolline.theme\"\nafter = \"pkill -USR2 btop\"\n\n[[template]]\nfrom = \"~/t/x\"\n",
        );
        assert_eq!(config.templates.len(), 1);
        assert_eq!(
            config.templates[0].after.as_deref(),
            Some("pkill -USR2 btop")
        );
        assert_eq!(problems.len(), 1);
        assert!(problems[0].message.contains("from and to"));
    }

    #[test]
    fn a_palette_names_the_colors_and_can_lend_its_accent() {
        let (config, problems) =
            parse("[desktop]\npalette = \"catppuccin-mocha\"\naccent = \"palette\"\n");
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(config.scheme(None).text, Rgba::hex(0xcdd6f4));
        assert_eq!(config.palette(None).accent, Rgba::hex(0xcba6f7));
        let (light, _) = parse("[desktop]\npalette = \"wallpaper-light\"\n");
        assert!(light.scheme(None).light);
        let (_, problems) = parse("[desktop]\npalette = \"catpuccin-mocha\"\n");
        assert_eq!(
            problems[0].hint.as_deref(),
            Some("did you mean “catppuccin-mocha”?")
        );
    }

    #[test]
    fn cards_and_popups_are_placed_and_styled() {
        let (config, problems) = parse(
            "[notifications]\nposition = \"bottom-left\"\n\n[style.notifications]\nradius = 4\nopacity = 0.8\n\n[style.osd]\nsize = 1.2\n",
        );
        assert!(problems.is_empty(), "{problems:?}");
        assert_eq!(config.alerts.position, Corner::BottomLeft);
        assert_eq!(config.style.cards.radius, Some(4));
        assert_eq!(config.style.cards.opacity, Some(0.8));
        assert_eq!(config.style.osd.size, Some(1.2));
        let (_, problems) = parse("[notifications]\nposition = \"left\"\n");
        assert_eq!(problems.len(), 1);
    }

    fn parse(src: &str) -> (Config, Vec<Diagnostic>) {
        Config::parse(src)
    }

    #[test]
    fn apps_can_be_muted_or_always_shown() {
        let (config, problems) =
            Config::parse("[notifications]\nmute = [\"discord\"]\nalways = [\"Telegram\"]\n");
        assert_eq!(problems, vec![]);
        assert!(config.alerts.muted("Discord"));
        assert!(config.alerts.always("telegram"));
        assert!(!config.alerts.muted("slack"));
    }

    #[test]
    fn calendars_are_files_links_or_caldav() {
        let (config, problems) = Config::parse(
            "[bar]\ncalendars = [\n  \"~/home.ics\",\n  { caldav = \"https://dav.example.org/me/\", user = \"me\", password = \"x\", colour = \"red\" },\n  { caldav = \"https://dav.example.org/them/\" },\n]\n",
        );
        assert_eq!(
            config.calendars,
            [
                Calendar::Ics("~/home.ics".into()),
                Calendar::CalDav {
                    url: "https://dav.example.org/me/".into(),
                    user: "me".into()
                }
            ]
        );
        let messages: Vec<&str> = problems.iter().map(|p| p.message.as_str()).collect();
        assert_eq!(
            messages,
            [
                "unknown option “colour”",
                "passwords aren't read from this file",
                "a CalDAV calendar needs caldav and user"
            ]
        );
        assert_eq!(problems[2].line, 5);

        let (config, problems) = Config::parse("[bar]\ncalendars = [\"a.ics\", 5]\n");
        assert_eq!(
            problems[0].message,
            r#"“calendars” should be a list of files and links, or { caldav = "…", user = "…" }"#
        );
        assert!(config.calendars.is_empty());
    }

    #[test]
    fn surfaces_take_their_own_look() {
        let (config, problems) = Config::parse(
            "[style.launcher]\nradius = 8\nsize = 1.2\ngrid = true\n\n[style.panel]\nopacity = 0.9\nsize = 3\n",
        );
        assert_eq!(problems.len(), 1, "a panel three times the size is refused");
        assert_eq!(config.style.launcher.size, Some(1.2));
        assert_eq!(config.style.launcher.radius, Some(8));
        assert!(config.style.grid);
        assert_eq!(config.style.panel.size, None);
        assert_eq!(config.style.panel.opacity, Some(0.9));
    }

    #[test]
    fn modes_say_when_they_switch_themselves_on() {
        let (config, problems) = Config::parse(
            "[[mode]]\nname = \"Play\"\nwhen = [\"game\", \"monitor HDMI-A-1\"]\n\n[[mode]]\nname = \"Evening\"\nwhen = [\"20:00-07:00\", \"battery\"]\n\n[[mode]]\nname = \"Bad\"\nwhen = [\"25:00-01:00\"]\n",
        );
        assert_eq!(
            config.modes[0].when,
            [Trigger::Game, Trigger::Monitor("HDMI-A-1".into())]
        );
        assert_eq!(
            config.modes[1].when,
            [
                Trigger::Hours {
                    from: 1200,
                    until: 420
                },
                Trigger::Battery
            ]
        );
        assert_eq!(config.modes[1].when[0].text(), "20:00-07:00");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(Trigger::covers(1200, 420, 1380) && Trigger::covers(1200, 420, 60));
        assert!(!Trigger::covers(1200, 420, 720));
        assert!(Trigger::covers(540, 1080, 600) && !Trigger::covers(540, 1080, 1080));
    }

    #[test]
    fn empty_file_is_the_default() {
        assert_eq!(parse(""), (Config::default(), vec![]));
    }

    #[test]
    fn shipped_config_is_clean() {
        let (config, diagnostics) = parse(include_str!("../../../assets/config.toml"));
        assert_eq!(diagnostics, vec![]);
        assert!(config.modes.is_empty(), "no modes until you make one");
        assert_eq!(config.start(), None);
    }

    #[test]
    fn typo_is_reported_with_a_suggestion_and_the_rest_applies() {
        let (config, diagnostics) = parse("[layout]\ngaps_in = 4\nborders = false\n");
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].line, 2);
        assert_eq!(diagnostics[0].message, "unknown option “gaps_in”");
        assert_eq!(diagnostics[0].hint.as_deref(), Some("did you mean “gaps”?"));
        assert!(!config.layout.borders);
        assert_eq!(config.layout.gaps, Config::default().layout.gaps);
    }

    #[test]
    fn misspelled_section_and_mode_option() {
        let (_, diagnostics) =
            parse("[layut]\ngaps = 4\n\n[[mode]]\nname = \"Party\"\nwalpaper = \"x.jpg\"\n");
        let hints: Vec<_> = diagnostics
            .iter()
            .map(|d| (d.line, d.hint.clone()))
            .collect();
        assert_eq!(hints[0], (1, Some("did you mean “layout”?".into())));
        assert_eq!(hints[1], (6, Some("did you mean “wallpaper”?".into())));
    }

    #[test]
    fn battery_times_stand_in_only_where_given() {
        let (config, problems) = Config::parse(
            "[idle]\nlock_after = 5\nsuspend_after = 30\n\n[idle.battery]\nsuspend_after = 10\nscreen = 1\n",
        );
        assert_eq!(problems.len(), 1, "an unknown key is told: {problems:?}");
        let battery = config.idle.on_battery();
        assert_eq!((battery.lock_after, battery.suspend_after), (5, 10));
        assert_eq!(config.idle.suspend_after, 30);
        assert_eq!(battery.screen_off_after, config.idle.screen_off_after);
    }

    #[test]
    fn wrong_types_keep_defaults() {
        let (config, diagnostics) = parse("[layout]\ngaps = \"ten\"\nradius = 99\n");
        assert_eq!(config.layout, Config::default().layout);
        assert_eq!(
            diagnostics[0].message,
            "“gaps” should be a whole number from 0 to 64"
        );
        assert_eq!(
            diagnostics[1].message,
            "“radius” should be a whole number from 0 to 32"
        );
    }

    #[test]
    fn choices_suggest_the_closest_value() {
        let (config, diagnostics) = parse(
            "[general]\nmode = \"evenin\"\n\n[[mode]]\nname = \"Work\"\nnotifications = \"mention\"\n",
        );
        assert_eq!(config.start(), None);
        assert_eq!(diagnostics[0].message, "there is no mode called “evenin”");
        assert_eq!(diagnostics[0].hint.as_deref(), Some("modes you have: Work"));
        assert_eq!(
            diagnostics[1].hint.as_deref(),
            Some("did you mean “mentions”?")
        );
    }

    #[test]
    fn modes_need_names_and_unique_ones() {
        let (config, diagnostics) = parse(
            "[[mode]]\nicon = \"moon\"\n\n[[mode]]\nname = \"Night Owl\"\nkeys = { \"Mod+N\" = \"foot\", \"Mod +\" = \"x\" }\n\n[[mode]]\nname = \"night owl\"\n\n[general]\nmode = \"Night Owl\"\n",
        );
        assert_eq!(config.modes.len(), 1);
        assert_eq!(config.modes[0].key(), "night-owl");
        assert_eq!(
            config.modes[0].keys,
            [("Mod+N".to_owned(), "foot".to_owned())]
        );
        assert_eq!(config.start(), Some(0));
        let messages: Vec<&str> = diagnostics.iter().map(|d| d.message.as_str()).collect();
        assert_eq!(
            messages,
            [
                "a mode needs a name",
                "“Mod +” is not a key combination",
                "two modes are called “night owl”"
            ]
        );
    }

    #[test]
    fn accents_fall_back_from_mode_to_desktop() {
        let (config, diagnostics) = parse(
            "[desktop]\nwallpaper = \"night.jpg\"\n\n[[mode]]\nname = \"Deep\"\naccent = \"#3b2a7a\"\n\n[[mode]]\nname = \"Same\"\naccent = \"blue\"\n",
        );
        assert_eq!(
            config.palette(Some(0)).accent,
            palettes::readable(Rgba::hex(0x3b2a7a), &Scheme::DARK),
            "too dark to read, so lightened"
        );
        assert_eq!(config.modes[1].accent, None);
        assert_eq!(
            config.palette(Some(1)).accent,
            ACCENTS[2],
            "auto from night.jpg"
        );
        assert_eq!(config.palette(None).accent, ACCENTS[2]);
        assert_eq!(config.wallpaper(Some(0)), "night.jpg");
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].line, 10);
    }

    #[test]
    fn input_sections_only_exist_when_written() {
        let (config, diagnostics) = parse(
            "[keyboard]\nlayouts = [\"us\", \"ru\"]\nswitch = \"alt-shif\"\n\n[touchpad]\ntap = false\nspeed = 1.5\n",
        );
        assert_eq!(config.keyboard.layouts, ["us", "ru"]);
        assert_eq!(config.keyboard.switch, None);
        assert_eq!(config.keyboard.repeat_delay, None);
        assert_eq!(
            config.touchpad,
            Some(Touchpad {
                tap: false,
                ..Touchpad::default()
            })
        );
        assert_eq!(config.mouse, None);
        assert_eq!(
            diagnostics[0].hint.as_deref(),
            Some("did you mean “alt-shift”?")
        );
        assert_eq!(diagnostics[1].line, 7);

        let (_, diagnostics) = parse("[keyboard]\nlayouts = [\"English\"]\n");
        assert_eq!(
            diagnostics[0].message,
            "“English” is not a keyboard layout code"
        );
    }

    #[test]
    fn windows_and_app_rules() {
        let (config, diagnostics) = parse(
            "[windows]\nwidth = \"2/3\"\npresets = [\"1/3\", \"1/2\"]\ncenter = \"overflow\"\nopacity = 0.95\ninactive_opacity = 0.8\nanimations = 0\n\n[[rule]]\napp = \"pavucontrol\"\nfloating = true\nwidth = \"1/3\"\n\n[[rule]]\nfloating = true\n",
        );
        assert_eq!(config.windows.width, Some(Width::TwoThirds));
        assert_eq!(
            config.windows.presets,
            Some(vec![Width::Third, Width::Half])
        );
        assert_eq!(config.windows.center, Some(Center::Overflow));
        assert_eq!(config.windows.inactive_opacity, Some(0.8));
        assert_eq!(config.windows.animations, Some(0.0));
        assert_eq!(config.rules.len(), 1);
        assert_eq!(config.rules[0].floating, Some(true));
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].message, "a rule needs an app");

        let mut editor = Editor::parse("").unwrap();
        editor.add_rule(&config.rules[0]);
        editor.set("windows", "opacity", 0.9);
        let (again, problems) = parse(&editor.text());
        assert_eq!(problems, vec![]);
        assert_eq!(again.rules, config.rules);
        assert!(
            editor
                .lists("rule")
                .starts_with("[[rule]]\napp = \"pavucontrol\"")
        );
        editor.remove_rule(0);
        editor.unset("windows", "opacity");
        assert_eq!(parse(&editor.text()).0.windows.opacity, None);
    }

    #[test]
    fn punctuation_keys_read_as_niri_names_them() {
        let (config, diagnostics) = parse(
            "[shortcuts]\nkeys = \"Mod+/\"\nclipboard = \"Mod+Shift+,\"\n\n[[mode]]\nname = \"Work\"\nkeys = { \"Mod+[\" = \"foot\", \"Mod+`\" = \"btop\" }\n",
        );
        assert_eq!(diagnostics, vec![]);
        assert_eq!(config.shortcuts.keys, "Mod+Slash");
        assert_eq!(config.shortcuts.clipboard, "Mod+Shift+Comma");
        assert_eq!(config.modes[0].keys[0].0, "Mod+BracketLeft");
        assert_eq!(config.modes[0].keys[1].0, "Mod+Grave");
        let (_, diagnostics) = parse("[shortcuts]\nkeys = \"Mod+?\"\n");
        assert_eq!(diagnostics.len(), 1);
    }

    #[test]
    fn a_bar_option_written_as_a_table_is_not_a_screen() {
        let (config, diagnostics) = parse(
            "[bar.stats]\ncpu = true\n\n[bar.stat]\nleft = []\n\n[bar.HDMI-A-1]\nleft = []\n",
        );
        assert_eq!(diagnostics.len(), 2, "{diagnostics:?}");
        assert_eq!(
            diagnostics[0].message,
            "“stats” is a [bar] option, not a screen"
        );
        assert_eq!(
            diagnostics[1].hint.as_deref(),
            Some("did you mean the option “stats”?")
        );
        let screens: Vec<&str> = config
            .bar
            .per_screen
            .iter()
            .map(|(name, _)| name.as_str())
            .collect();
        assert_eq!(screens, ["HDMI-A-1", "stat"]);

        let (config, diagnostics) = parse("[bar]\nstats = [\"cpu\", \"temprature\"]\n");
        assert_eq!(
            diagnostics[0].hint.as_deref(),
            Some("did you mean “temperature”?")
        );
        assert!(config.bar.stats.cpu);
    }

    #[test]
    fn broken_syntax_is_reported_and_the_rest_applies() {
        let (config, diagnostics) = parse("[layout]\ngaps = \nborders = false\n");
        assert!(diagnostics.iter().any(|d| d.line == 2), "{diagnostics:?}");
        assert!(!config.layout.borders);
    }
}
