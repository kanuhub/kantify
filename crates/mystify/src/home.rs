//! Which sections the home page shows, and in what order.
use super::*;

/// The shortcuts at the top have no title of their own.
fn title(s: &HomeSection, grid: bool) -> &str {
    tr(if grid { "Quick access" } else { &s.title })
}
fn key(s: &HomeSection) -> &str {
    if s.uri.is_empty() { &s.title } else { &s.uri }
}
/// What the listener chose comes first in its order. A section they have not seen yet stays behind
/// the one Spotify put it behind.
fn arrange<'a>(sections: &'a [HomeSection], order: &[String]) -> Vec<(&'a HomeSection, bool)> {
    let place = |s: &HomeSection| order.iter().position(|k| k == key(s));
    let mut out: Vec<usize> = (0..sections.len()).filter(|n| place(&sections[*n]).is_some()).collect();
    out.sort_by_key(|n| place(&sections[*n]));
    for n in (0..sections.len()).filter(|n| place(&sections[*n]).is_none()) {
        let at = n.checked_sub(1).and_then(|before| out.iter().position(|m| *m == before)).map_or(0, |at| at + 1);
        out.insert(at, n);
    }
    out.into_iter().map(|n| (&sections[n], n == 0)).collect()
}

/// `order` with `a` and `b` in each other's place.
fn swapped(mut order: Vec<String>, a: &str, b: &str) -> Vec<String> {
    let at = |k: &str| order.iter().position(|o| o == k);
    if let (Some(a), Some(b)) = (at(a), at(b)) {
        order.swap(a, b);
    }
    order
}

/// Broad recommendation categories so duplicate artist-specific shelves can be toggled together.
#[derive(Debug, PartialEq, Eq)]
pub struct HomeGroup {
    pub key: &'static str,
    pub label: &'static str,
}

pub const HOME_GROUPS: &[HomeGroup] = &[
    HomeGroup { key: "for-fans-of", label: "For fans of …" },
    HomeGroup { key: "more-like", label: "More like …" },
    HomeGroup { key: "made-for", label: "Made for you" },
    HomeGroup { key: "because-you-listen", label: "Because you listen to …" },
    HomeGroup { key: "similar-to", label: "Similar to …" },
    HomeGroup { key: "fans-also-like", label: "Fans also like …" },
    HomeGroup { key: "jump-back-in", label: "Jump back in" },
    HomeGroup { key: "popular-with-listeners", label: "Popular with listeners of …" },
    HomeGroup { key: "recommended", label: "Recommended …" },
];

pub fn section_group(title: &str) -> Option<&'static HomeGroup> {
    let lower = title.trim().to_lowercase();
    let key = if lower == "for fans of" || lower.starts_with("for fans of ") {
        "for-fans-of"
    } else if lower.starts_with("more like ") || lower.starts_with("more of what you like") {
        "more-like"
    } else if lower.starts_with("made for ") {
        "made-for"
    } else if lower.starts_with("because you listen") || lower.starts_with("because you like") {
        "because-you-listen"
    } else if lower.starts_with("similar to ") {
        "similar-to"
    } else if lower.starts_with("fans also like") {
        "fans-also-like"
    } else if lower.starts_with("jump back in") {
        "jump-back-in"
    } else if lower.starts_with("popular with listeners of ") {
        "popular-with-listeners"
    } else if lower.starts_with("recommended ") {
        "recommended"
    } else {
        return None;
    };
    HOME_GROUPS.iter().find(|g| g.key == key)
}

/// The artists named on a card. Albums only say them in their subtitle, among the kind and date.
pub fn card_artists(c: &Card) -> Vec<String> {
    if let Some(t) = &c.track {
        if !t.artists.is_empty() {
            return t.artists.iter().map(|a| a.name.clone()).collect();
        }
    }
    if c.uri.starts_with("spotify:artist:") {
        return vec![c.title.clone()];
    }
    if !c.uri.starts_with("spotify:album:") && !c.uri.starts_with("spotify:track:") {
        return Vec::new();
    }
    let dated = |p: &str| p.len() >= 4 && p.chars().take(4).all(|c| c.is_ascii_digit()) && (p.len() == 4 || p[4..].starts_with('-'));
    c.subtitle
        .split(" · ")
        .map(str::trim)
        .find(|p| !p.is_empty() && !dated(p) && !matches!(*p, "Album" | "Single" | "EP" | "Compilation"))
        .map_or_else(Vec::new, |p| p.split(", ").map(str::to_owned).collect())
}

impl Extras {
    pub fn home_shows(&self, c: &Card) -> bool {
        !self.home_hidden_cards.iter().any(|(uri, _)| *uri == c.uri)
            && (self.home_hidden_artists.is_empty()
                || !card_artists(c).iter().any(|a| self.home_hidden_artists.iter().any(|h| h.eq_ignore_ascii_case(a))))
    }
    /// The cards of a shelf that are not hidden.
    pub fn home_visible<'a>(&self, cards: &'a [Card]) -> std::borrow::Cow<'a, [Card]> {
        if cards.iter().all(|c| self.home_shows(c)) {
            cards.into()
        } else {
            cards.iter().filter(|c| self.home_shows(c)).cloned().collect::<Vec<_>>().into()
        }
    }
    pub fn hide_from_home(&mut self, uri: String, name: String) {
        if !self.home_hidden_cards.iter().any(|(u, _)| *u == uri) {
            self.home_hidden_cards.push((uri, name));
        }
    }
    pub fn hide_artist_from_home(&mut self, name: String) {
        if !self.home_hidden_artists.iter().any(|h| h.eq_ignore_ascii_case(&name)) {
            self.home_hidden_artists.push(name);
        }
    }
    /// The sections to show. `true` marks the grid of shortcuts.
    pub fn home_sections<'a>(&self, h: &'a HomeData) -> Vec<(&'a HomeSection, bool)> {
        let mut all = arrange(&h.sections, &self.home_order);
        all.retain(|(s, _)| !self.home_hides_section(s));
        all
    }
    fn home_hides(&self, key: &str) -> bool {
        self.home_hidden.iter().any(|(k, _)| k == key)
    }
    fn home_hides_group(&self, key: &str) -> bool {
        self.home_hidden_groups.iter().any(|k| k == key)
    }
    fn home_hides_section(&self, s: &HomeSection) -> bool {
        self.home_hides(key(s))
            || section_group(&s.title).is_some_and(|g| self.home_hides_group(g.key))
    }
}

impl Desk {
    /// The card behind a menu, when the menu was opened on the home page or on one of its lists.
    pub(crate) fn home_card(&self, uri: &str) -> Option<Card> {
        let from_home = match &self.route {
            Route::Home(_) | Route::Releases => true,
            r => self.v.home_cards.contains(r),
        };
        if !from_home {
            return None;
        }
        let found = |cards: &[Card]| cards.iter().find(|c| c.uri == uri).cloned();
        match self.pages.get(&self.route).map(AsRef::as_ref)? {
            Page::Home(h) => h.sections.iter().find_map(|s| found(&s.cards)),
            Page::Cards(p) => found(&p.cards),
            _ => None,
        }
    }

    pub fn home_settings(&mut self, ui: &mut Ui) {
        self.settings_card(
            ui,
            "home",
            tr("Home page"),
            tr("Choose which categories and sections appear on Home"),
            |this, ui| {
                let hidden_total = this.extra.home_hidden_groups.len()
                    + this
                        .extra
                        .home_hidden
                        .iter()
                        .filter(|(_, name)| section_group(name).is_none())
                        .count()
                    + this.extra.home_hidden_cards.len()
                    + this.extra.home_hidden_artists.len();
                let state = if hidden_total == 0 {
                    tr("All shown").to_string()
                } else {
                    format!("{hidden_total} {}", tr("hidden"))
                };
                if !this.fold(ui, "home", tr("Sections on the home page"), &state) {
                    return;
                }
                this.fold_body(ui, |this, ui| {
                    let route = Route::home();
                    this.ensure(&route);
                    let Some(page) = this.pages.get(&route).cloned() else {
                        spinner_row(ui);
                        return;
                    };
                    let Page::Home(h) = page.as_ref() else { return };
                    settings::setting_hint(
                        ui,
                        tr("Hide whole recommendation categories at once, or reorder and toggle individual sections below."),
                    );

                    let mut group_counts: HashMap<&'static str, usize> = HashMap::new();
                    for s in &h.sections {
                        if let Some(g) = section_group(&s.title) {
                            *group_counts.entry(g.key).or_insert(0) += 1;
                        }
                    }
                    const ALWAYS_SHOWN_GROUPS: [&str; 4] = ["for-fans-of", "more-like", "made-for", "because-you-listen"];
                    let visible_groups: Vec<&'static HomeGroup> = HOME_GROUPS
                        .iter()
                        .filter(|g| {
                            group_counts.get(g.key).copied().unwrap_or(0) > 0
                                || this.extra.home_hides_group(g.key)
                                || ALWAYS_SHOWN_GROUPS.contains(&g.key)
                        })
                        .collect();
                    if !visible_groups.is_empty() {
                        let hdr = row(ui, 24.);
                        text(ui, hdr, tr("Categories"), 12., Weight::Bold, accent_color().lerp(WHITE, 0.45));
                        for g in visible_groups {
                            let count = group_counts.get(g.key).copied().unwrap_or(0);
                            let label = if count > 0 {
                                format!("{} ({count})", tr(g.label))
                            } else {
                                tr(g.label).to_string()
                            };
                            let shown = !this.extra.home_hides_group(g.key);
                            let b = this.setting_with(ui, &label, 52.);
                            let mut on = shown;
                            let r = ui.in_rect(("home-group", g.key), sub(b, 0., 3., 52., 32.), |ui| {
                                ui.add(Toggle::new(&mut on).scale(0.86).tint(accent_color()))
                            });
                            ui.ctx.access_label(r.id, &label);
                            if r.changed() {
                                if on {
                                    this.extra.home_hidden_groups.retain(|k| k != g.key);
                                    this.extra
                                        .home_hidden
                                        .retain(|(_, name)| section_group(name).map(|x| x.key) != Some(g.key));
                                } else if !this.extra.home_hides_group(g.key) {
                                    this.extra.home_hidden_groups.push(g.key.to_string());
                                }
                                this.save();
                            }
                        }
                        ui.space(6.);
                    }

                    // Collapse dynamic artist-specific shelves into Categories above and deduplicate titles.
                    let mut seen_titles: HashSet<String> = HashSet::new();
                    let mut rows: Vec<(String, String)> = Vec::new();
                    for (s, grid) in arrange(&h.sections, &this.extra.home_order) {
                        let name = title(s, grid);
                        // Those of a hidden category are handled by its switch above.
                        if section_group(&s.title).is_some_and(|g| this.extra.home_hides_group(g.key)) {
                            continue;
                        }
                        let norm = name.trim().to_lowercase();
                        if !seen_titles.insert(norm) {
                            continue;
                        }
                        rows.push((key(s).into(), name.into()));
                    }
                    for gone in &this.extra.home_hidden {
                        if section_group(&gone.1).is_some_and(|g| this.extra.home_hides_group(g.key)) {
                            continue;
                        }
                        let norm = gone.1.trim().to_lowercase();
                        if !rows.iter().any(|r| r.0 == gone.0) && seen_titles.insert(norm) {
                            rows.push(gone.clone())
                        }
                    }
                    if !rows.is_empty() {
                        let hdr = row(ui, 24.);
                        text(ui, hdr, tr("Individual sections"), 12., Weight::Bold, accent_color().lerp(WHITE, 0.45));
                    }
                    let mut to = None;
                    for (n, (key, name)) in rows.iter().enumerate() {
                        let shown = !this.extra.home_hides(key);
                        let b = this.setting_with(ui, name, 136.);
                        for (up, x, i, label) in [(true, 0., Icon::ArrowUp, tr("Move up")), (false, 38., Icon::ArrowDown, tr("Move down"))] {
                            let other = if up { n.checked_sub(1) } else { Some(n + 1).filter(|m| *m < rows.len()) };
                            let pressed = ui.add_enabled(other.is_some(), |ui| icon(ui, ("home-move", key, up), sub(b, x, 0., 34., 34.), i, &format!("{label}: {name}"), false));
                            if let Some(other) = other.filter(|_| pressed) {
                                to = Some((n, other))
                            }
                        }
                        let mut on = shown;
                        let r = ui.in_rect(("home-shown", key), sub(b, 84., 3., 52., 32.), |ui| ui.add(Toggle::new(&mut on).scale(0.86).tint(accent_color())));
                        ui.ctx.access_label(r.id, name);
                        if r.changed() {
                            if on {
                                this.extra.home_hidden.retain(|(k, _)| k != key)
                            } else {
                                this.extra.home_hidden.push((key.clone(), name.clone()))
                            }
                            this.save()
                        }
                    }
                    if let Some((a, b)) = to {
                        let order = arrange(&h.sections, &this.extra.home_order).iter().map(|(s, _)| key(s).to_owned()).collect();
                        this.extra.home_order = swapped(order, &rows[a].0, &rows[b].0);
                        this.save()
                    }
                    if !(this.extra.home_hidden_cards.is_empty() && this.extra.home_hidden_artists.is_empty()) {
                        let hdr = row(ui, 24.);
                        text(ui, hdr, tr("Hidden from Home"), 12., Weight::Bold, accent_color().lerp(WHITE, 0.45));
                        let mut back = None;
                        let cards = this.extra.home_hidden_cards.iter().map(|(_, name)| name.clone());
                        let names: Vec<String> = cards.chain(this.extra.home_hidden_artists.iter().cloned()).collect();
                        for (n, name) in names.iter().enumerate() {
                            let w = button_width(ui, tr("Show again"), 13., 34., 96.);
                            let b = this.setting_with(ui, name, w);
                            if pill(ui, ("home-unhide", n), sub(b, 0., 2., w, 32.), tr("Show again"), None, false) {
                                back = Some(n);
                            }
                        }
                        if let Some(n) = back {
                            match n.checked_sub(this.extra.home_hidden_cards.len()) {
                                Some(artist) => drop(this.extra.home_hidden_artists.remove(artist)),
                                None => drop(this.extra.home_hidden_cards.remove(n)),
                            }
                            this.save()
                        }
                        ui.space(6.);
                    }
                    if !(this.extra.home_order.is_empty()
                        && this.extra.home_hidden.is_empty()
                        && this.extra.home_hidden_groups.is_empty()
                        && this.extra.home_hidden_cards.is_empty()
                        && this.extra.home_hidden_artists.is_empty())
                        && action(ui, tr("Reset"), Icon::Repeat, false)
                    {
                        this.extra.home_order.clear();
                        this.extra.home_hidden.clear();
                        this.extra.home_hidden_groups.clear();
                        this.extra.home_hidden_cards.clear();
                        this.extra.home_hidden_artists.clear();
                        this.save()
                    }
                });
            },
        );
    }
}
fn spinner_row(ui: &mut Ui) {
    let a = row(ui, 48.);
    spinner(ui, a.center(), 0.7)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn home(names: &[&str]) -> HomeData {
        let section = |n: &&str| HomeSection { uri: format!("spotify:section:{n}"), title: n.to_string(), subtitle: String::new(), cards: vec![] };
        HomeData { sections: names.iter().map(section).collect(), ..Default::default() }
    }
    fn names<'a>(e: &Extras, h: &'a HomeData) -> Vec<&'a str> {
        e.home_sections(h).into_iter().map(|(s, _)| s.title.as_str()).collect()
    }

    #[test]
    fn sections_follow_the_listener_and_new_ones_find_their_place() {
        let mut e = Extras::default();
        let today = home(&["grid", "a", "b", "c"]);
        assert_eq!(names(&e, &today), ["grid", "a", "b", "c"]);
        let keys = |names: &[&str]| names.iter().map(|n| format!("spotify:section:{n}")).collect::<Vec<_>>();
        e.home_order = keys(&["c", "grid", "b", "a"]);
        assert_eq!(names(&e, &today), ["c", "grid", "b", "a"]);
        assert_eq!(e.home_sections(&today).iter().map(|s| s.1).collect::<Vec<_>>(), [false, true, false, false], "the grid stays one wherever it is");
        // Tomorrow b is gone, and two are new.
        assert_eq!(names(&e, &home(&["grid", "x", "a", "c", "y"])), ["c", "y", "grid", "x", "a"]);
        e.home_hidden = vec![("spotify:section:a".into(), "a".into()), ("spotify:section:gone".into(), "gone".into())];
        assert_eq!(names(&e, &today), ["c", "grid", "b"]);
        let saved: Extras = serde_json::from_slice(&serde_json::to_vec(&e).unwrap()).unwrap();
        assert_eq!(names(&saved, &today), ["c", "grid", "b"]);
    }

    #[test]
    fn groups_hide_matching_dynamic_shelves_together() {
        assert_eq!(section_group("For fans of Oscar").map(|g| g.key), Some("for-fans-of"));
        assert_eq!(section_group("For Fans Of Deftones").map(|g| g.key), Some("for-fans-of"));
        assert_eq!(section_group("More like Chase Atlantic").map(|g| g.key), Some("more-like"));
        assert_eq!(section_group("Made For Angel").map(|g| g.key), Some("made-for"));
        assert_eq!(section_group("Because you listen to Radiohead").map(|g| g.key), Some("because-you-listen"));
        assert_eq!(section_group("Popular with listeners of Twenty Three Pilots").map(|g| g.key), Some("popular-with-listeners"));
        assert_eq!(section_group("Recently played"), None);

        let h = home(&[
            "grid",
            "Recently played",
            "For fans of Oscar",
            "For fans of Christopher Tin",
            "For fans of Deftones",
            "More like Chase Atlantic",
            "Made For Angel",
        ]);
        let mut e = Extras::default();
        e.home_hidden_groups = vec!["for-fans-of".into(), "more-like".into()];
        assert_eq!(names(&e, &h), ["grid", "Recently played", "Made For Angel"]);

        e.track_columns = TrackColumns { hide_album: false, hide_added: true, hide_plays: true, hide_time: false, ..Default::default() };
        let saved: Extras = serde_json::from_slice(&serde_json::to_vec(&e).unwrap()).unwrap();
        assert_eq!(names(&saved, &h), ["grid", "Recently played", "Made For Angel"]);
        assert_eq!(saved.track_columns, e.track_columns);
        assert_eq!(saved.track_columns.visible_count(), 2);
    }

    #[test]
    fn hidden_cards_and_artists_stay_off() {
        let card = |uri: &str, title: &str, subtitle: &str| Card {
            uri: uri.into(), kind: EntityKind::Album, title: title.into(), subtitle: subtitle.into(),
            art: Default::default(), color: None, round: false, track: None,
        };
        let cards = [
            card("spotify:album:1", "One", "Ada · Single · 2026-01-02"),
            card("spotify:album:2", "Two", "2026-01-02 · Bob, Ada"),
            card("spotify:album:3", "Three", "Cleo"),
            card("spotify:artist:4", "Ada", "Artist"),
            card("spotify:playlist:5", "Mix", "Ada"),
        ];
        let mut e = Extras::default();
        assert_eq!(e.home_visible(&cards).len(), 5);
        e.hide_artist_from_home("Ada".into());
        assert_eq!(e.home_visible(&cards).iter().map(|c| c.title.as_str()).collect::<Vec<_>>(), ["Three", "Mix"]);
        e.hide_from_home("spotify:playlist:5".into(), "Mix".into());
        assert_eq!(e.home_visible(&cards).len(), 1);
    }

    #[test]
    fn moving_swaps_two_sections_and_keeps_the_rest() {
        let order = ["a", "b", "c", "d"].map(String::from).to_vec();
        assert_eq!(swapped(order.clone(), "a", "c"), ["c", "b", "a", "d"]);
        assert_eq!(swapped(order.clone(), "a", "gone"), order);
    }
}
