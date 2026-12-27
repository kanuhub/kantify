//! The terminal look of the Kantify layout: framed panels with their names on the border, a
//! monospace font, and the name of the app in ASCII art.
use super::*;

pub const FONT: &str = "JetBrains Mono";
const BORDER: u32 = 0x2a2a2a;
const LABEL: u32 = 0x5c5c5c;

/// Puts the terminal look on once: its layout, the library as a row of covers and the song on the
/// right. Whatever is changed afterwards stays.
pub fn first_start() {
    let done = user_data::data_dir().join("terminal-look");
    if done.exists() || std::fs::create_dir_all(user_data::data_dir()).is_err() {
        return;
    }
    skin::store(Skin::Spotify);
    skin::store_value("theme", serde_json::json!(""));
    skin::store_value("compact", serde_json::json!(true));
    skin::store_value("open_pane", serde_json::json!(Pane::Details));
    let _ = std::fs::write(done, "");
}

/// The border of a panel, with its name on the top edge. It lies above the panel, below menus.
pub fn frame(ctx: &mut Context, a: Rect, name: &str, shown: f32) {
    if shown < 0.01 || a.width() < 60. {
        return;
    }
    let id = Id::new(("terminal-frame", name));
    let layer = ctx.layer(id, Order::Bar);
    let screen = ctx.screen;
    let mut ui = Ui::new(ctx, layer, id, screen);
    ui.opacity = shown;
    ui.painter().stroke(a, 2., 1., Color::hex(BORDER));
    let w = ui.ctx.measure(name, 11., Weight::Regular).x;
    let label = rect(a.left() + 10., a.top() - 7., w + 8., 14.);
    let back = css::active().bg_top.unwrap_or(Color::BLACK);
    ui.painter().fill(label, 0., back);
    center(&mut ui, label, name, 11., Weight::Regular, Color::hex(LABEL));
}

const ART: [&str; 6] = [
    r"    __               __  _ ____            __        _",
    r"   / /______ _____  / /_(_) __/_  __      / /___  __(_)",
    r"  / //_/ __ `/ __ \/ __/ / /_/ / / /_____/ __/ / / / /",
    r" / ,< / /_/ / / / / /_/ / __/ /_/ /_____/ /_/ /_/ / /",
    r"/_/|_|\__,_/_/ /_/\__/_/_/  \__, /      \__/\__,_/_/",
    r"                           /____/",
];

/// The name of the app in ASCII art, where there is room for it.
pub fn banner(ui: &mut Ui) {
    const SIZE: f32 = 11.;
    const LINE: f32 = 11.;
    let width = ART.iter().map(|l| ui.ctx.measure(l, SIZE, Weight::Regular).x).fold(0., f32::max);
    if width > ui.available_width() {
        return;
    }
    ui.space(14.);
    let a = row(ui, LINE * ART.len() as f32);
    for (n, line) in ART.iter().enumerate() {
        // Laid out directly: `text` would cut the spaces and shorten the line.
        let layout = ui.layout_text(line, &TextStyle::new(SIZE));
        ui.painter().text(vec2(a.left(), a.top() + n as f32 * LINE), &layout, accent_color());
    }
    ui.space(14.);
}

/// The seek bar: a thick line over the whole width with both times in the middle.
pub fn seek_line(ui: &mut Ui, a: Rect, pos: f32, label: &str) {
    let fill = accent_color();
    ui.painter().fill(a, 0., fill.fade(0.55));
    ui.painter().fill(rect(a.left(), a.top(), a.width() * pos.clamp(0., 1.), a.height()), 0., fill);
    center(ui, a, label, 11., Weight::Bold, Color::hex(0xe8b4c8));
}
