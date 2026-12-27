//! The terminal look of the Kantify layout: framed panels with their names on the border, a
//! monospace font, and the name of the app in ASCII art.
use super::*;

pub const FONT: &str = "JetBrains Mono";
/// The usual color of the look, and those on offer.
pub const ACCENT: u32 = 0x35a79c;
pub const COLORS: [(&str, u32); 8] = [
    ("Teal", ACCENT), ("Green", 0x5fb865), ("Blue", 0x5599e0), ("Purple", 0x9d7cd8),
    ("Pink", 0xe07aa8), ("Red", 0xe06c6c), ("Orange", 0xe0954f), ("Yellow", 0xd8c25a),
];
const BORDER: u32 = 0x2a2a2a;
const LABEL: u32 = 0x5c5c5c;

/// Before it was a choice of its own, this look took the place of the flat one. Whoever has
/// been using it stays on it.
pub fn first_start() {
    let dir = user_data::data_dir();
    let done = dir.join("terminal-skin");
    if done.exists() || !dir.join("terminal-look").exists() {
        return;
    }
    let flat = std::fs::read(dir.join("interface.json"))
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .is_some_and(|v| v["skin"] == serde_json::json!(Skin::Spotify));
    if flat {
        skin::store(Skin::Terminal);
    }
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
    let over = ui.ctx.input.pointer.is_some_and(|p| a.contains(p));
    let lit = ui.ctx.animate_bool(id.with("lit"), over, Tuning::SNAP).clamp(0., 1.);
    ui.painter().stroke(a, 2., 1., Color::hex(BORDER).lerp(accent_color(), lit * 0.85));
    let w = ui.ctx.measure(name, 11., Weight::Regular).x;
    let label = rect(a.left() + 10., a.top() - 7., w + 8., 14.);
    let back = css::active().bg_top.unwrap_or(Color::BLACK);
    ui.painter().fill(label, 0., back);
    center(&mut ui, label, name, 11., Weight::Regular, Color::hex(LABEL).lerp(accent_color(), lit));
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
pub fn seek_line(ui: &mut Ui, a: Rect, pos: f32, label: &str, over: bool) {
    let t = ui.ctx.animate_bool(Id::new("seek-line-lit"), over, Tuning::SNAP).clamp(0., 1.);
    let fill = accent_color().lerp(Color::WHITE, 0.18 * t);
    let a = a.expand(2. * t);
    ui.painter().fill(a, 0., fill.fade(0.55));
    ui.painter().fill(rect(a.left(), a.top(), a.width() * pos.clamp(0., 1.), a.height()), 0., fill);
    center(ui, a, label, 11., Weight::Bold, Color::WHITE);
}
