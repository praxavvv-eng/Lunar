use super::*;

/// How far the first shelf rides up over the feature artwork.
const HERO_OVERLAP: f32 = 68.;
/// A title joins Continue Watching once this much has actually been reached.
/// Shorter positions are still saved and still resume from the detail page.
pub(super) const SHELF_MIN_SECS: f64 = 30.;
/// Room kept at the top right for the window controls overlay.
pub(super) const CONTROLS_WIDTH: f32 = 150.;
pub(super) const NAV_STYLES: [&str; 4] = [
    "Floating Capsule",
    "Minimal Underline",
    "Compact Icons",
    "Cinema Bar",
];
/// Every navigation style shows these destinations in this order.
const NAV_ITEMS: [(usize, &str); 7] = [
    (0, icon::HOUSE),
    (2, icon::FILM),
    (3, icon::TV),
    (4, icon::HEART),
    (5, icon::SPARKLES),
    (1, icon::SEARCH),
    (6, icon::SETTINGS),
];
/// Small drawing of a navigation style for the Appearance settings.
pub(super) fn nav_preview(p: &egui::Painter, r: Rect, style: usize, accent: Color32) {
    p.rect_filled(r, 10, Color32::from_rgb(12, 12, 14));
    let y = r.top() + 16.;
    let dim = Color32::from_white_alpha(90);
    let bar = |x: f32, w: f32, c: Color32| {
        p.rect_filled(Rect::from_center_size(pos2(x, y), vec2(w, 4.)), 2, c);
    };
    let cx = r.center().x;
    match style {
        0 => {
            p.rect_filled(
                Rect::from_center_size(pos2(cx, y), vec2(112., 16.)),
                8,
                Color32::from_white_alpha(24),
            );
            p.rect_filled(
                Rect::from_center_size(pos2(cx - 40., y), vec2(24., 10.)),
                5,
                Color32::WHITE,
            );
            for i in 0..3 {
                bar(cx - 10. + i as f32 * 24., 16., dim);
            }
        }
        1 => {
            for i in 0..4 {
                bar(
                    cx - 39. + i as f32 * 26.,
                    18.,
                    if i == 0 { Color32::WHITE } else { dim },
                );
            }
            p.rect_filled(
                Rect::from_center_size(pos2(cx - 39., y + 8.), vec2(18., 2.)),
                1,
                accent,
            );
        }
        2 => {
            p.rect_filled(
                Rect::from_center_size(pos2(cx, y), vec2(94., 18.)),
                9,
                Color32::from_white_alpha(24),
            );
            p.rect_filled(
                Rect::from_center_size(pos2(cx - 28., y), vec2(28., 12.)),
                6,
                Color32::WHITE,
            );
            for i in 0..4 {
                p.circle_filled(pos2(cx - 4. + i as f32 * 13., y), 3., dim);
            }
        }
        _ => {
            p.rect_filled(
                Rect::from_min_size(r.min, vec2(r.width(), 30.)),
                10,
                Color32::from_white_alpha(18),
            );
            p.circle_filled(pos2(r.left() + 12., y), 5., accent);
            for i in 0..3 {
                bar(
                    r.left() + 34. + i as f32 * 22.,
                    15.,
                    if i == 0 { Color32::WHITE } else { dim },
                );
            }
            p.circle_filled(pos2(r.right() - 26., y), 3., dim);
            p.circle_filled(pos2(r.right() - 13., y), 3., dim);
        }
    }
    p.rect_filled(
        Rect::from_min_max(r.min + vec2(10., 40.), r.max - vec2(10., 12.)),
        6,
        Color32::from_white_alpha(14),
    );
}

#[derive(Default)]
pub(super) struct Shelves {
    pub dirty: bool,
    pub rows: [Vec<Arc<Group>>; 6],
    pub featured: Vec<Arc<Group>>,
    pub slide: usize,
    pub previous: usize,
    pub since: f64,
    pub changed_at: f64,
    pub results: Vec<Arc<Group>>,
    pub filter: Option<(usize, String)>,
}
pub(super) fn inset_of(width: f32) -> f32 {
    (width * 0.042).clamp(22., 80.).round()
}
fn inset(ui: &Ui) -> f32 {
    inset_of(ui.available_width())
}
fn name<'a>(g: &'a Group, m: &'a TmdbSeriesInfo) -> &'a str {
    if m.name.is_empty() {
        &g.title
    } else {
        &m.name
    }
}
fn year(g: &Group, m: &TmdbSeriesInfo) -> String {
    if m.release_year.is_empty() {
        g.year.map(|y| y.to_string()).unwrap_or_default()
    } else {
        m.release_year.clone()
    }
}
fn caption(g: &Group, m: &TmdbSeriesInfo) -> String {
    let mut a = vec![year(g, m)];
    if m.vote_average > 0. {
        a.push(format!("{:.1}/10", m.vote_average))
    }
    if g.cat != 0 {
        a.push(format!("{} ep", g.files.len()))
    }
    a.retain(|s| !s.is_empty());
    a.join("  ·  ")
}
fn orbit(p: &egui::Painter, r: Rect, a: Color32, lunar: &egui::TextureHandle) {
    let p = p.with_clip_rect(r.intersect(p.clip_rect()));
    let c = r.center() + vec2(r.width() * 0.24, 0.);
    let size = r.height() * 0.22;
    for i in (0..38).rev() {
        let f = i as f32 / 38.;
        p.circle_filled(c, size * (1. + 2.2 * f), a.gamma_multiply(0.030 * (1. - f)));
    }
    picture(
        &p,
        Rect::from_center_size(c, vec2(size * 2., size * 2.)),
        lunar,
        0,
    );
}
pub(super) const NAV_HEIGHT: f32 = 86.;
impl ValorShellApp {
    /// Header navigation. All styles share these destinations and behaviour.
    pub(super) fn nav(&mut self, ui: &mut Ui, bounds: Rect) {
        let style = self.prefs.nav_style.min(NAV_STYLES.len() - 1);
        let bar = style == 3;
        let accent = ui.visuals().hyperlink_color;
        let pad = inset_of(bounds.width());
        if bar {
            let header = Rect::from_min_size(bounds.min, vec2(bounds.width(), 76.));
            glass(
                ui.painter(),
                header.expand2(vec2(2., 0.)).translate(vec2(0., -1.)),
                0,
                0.,
            );
        }
        let mid = bounds.top() + if bar { 38. } else { 41. };
        let logo = Rect::from_center_size(pos2(bounds.left() + pad + 16., mid), vec2(32., 32.));
        picture(ui.painter(), logo, &self.lunar, 0);
        let mut left_edge = logo.right();
        if bounds.width() > 1080. {
            let word = ui.painter().text(
                logo.right_center() + vec2(10., 0.),
                Align2::LEFT_CENTER,
                "Lunar",
                bold(19.),
                WHITE,
            );
            left_edge = word.right();
        }
        let font = medium(14.);
        let text_width = |ui: &Ui, page: usize| {
            ui.painter()
                .layout_no_wrap(PAGES[page].into(), font.clone(), WHITE)
                .size()
                .x
        };
        // Words where they fit; icons when the style or the window asks for them.
        let room = bounds.width() - 2. * (left_edge - bounds.left() + 16.);
        let words: f32 = NAV_ITEMS[..5]
            .iter()
            .map(|(page, _)| text_width(ui, *page))
            .sum();
        let spacing = if words + 5. * 34. + 98. <= room {
            34.
        } else {
            18.
        };
        // The bar starts beside the logo and must stop short of its right-hand buttons.
        let crowded = bar
            && left_edge - bounds.left() + 27. + words + 5. * spacing
                > bounds.width() - CONTROLS_WIDTH - 88.;
        let icons = style == 2 || crowded || words + 5. * spacing + 98. > room;
        let widths: Vec<f32> = NAV_ITEMS
            .iter()
            .enumerate()
            .map(|(i, (page, _))| {
                if i >= 5 {
                    44.
                } else if !icons {
                    text_width(ui, *page) + spacing
                } else if style == 2 && self.page == *page {
                    text_width(ui, *page) + 54.
                } else {
                    46.
                }
            })
            .collect();
        let total: f32 = widths.iter().sum::<f32>() + 10.;
        let left = if bar {
            left_edge + 22.
        } else {
            (bounds.center().x - total * 0.5).max(left_edge + 14.)
        }
        .round();
        let top = mid - 23.;
        if style == 0 || style == 2 {
            let capsule = Rect::from_min_size(pos2(left, top), vec2(total, 46.));
            glass(ui.painter(), capsule, 23, 0.);
        }
        let indicator = ui.painter().add(egui::Shape::Noop);
        let mut x = left + 5.;
        for (i, (page, code)) in NAV_ITEMS.into_iter().enumerate() {
            if bar && i == 5 {
                x = bounds.right() - CONTROLS_WIDTH - 88.;
            }
            let rect = Rect::from_min_size(pos2(x, top + 5.), vec2(widths[i], 36.));
            x += widths[i];
            let response = ui.interact(rect, ui.scope_id().with(("nav", page)), Sense::click());
            let t = focus(ui, &response, rect, 18);
            let selected = self.page == page;
            let filled = style == 0 || style == 2;
            if selected {
                let slide = ui.ctx().animate_value_with_time(
                    egui::Id::unique(("nav-x", style)),
                    rect.left() - left,
                    0.22,
                );
                let width = ui.ctx().animate_value_with_time(
                    egui::Id::unique(("nav-w", style)),
                    rect.width(),
                    0.22,
                );
                let moving =
                    Rect::from_min_size(pos2(left + slide, rect.top()), vec2(width, rect.height()));
                let shape = if filled {
                    egui::epaint::RectShape::filled(moving, 18, Color32::WHITE)
                } else {
                    let line = Rect::from_center_size(
                        pos2(moving.center().x, moving.bottom() + 1.),
                        vec2((moving.width() - 20.).max(16.), 3.),
                    );
                    egui::epaint::RectShape::filled(
                        line,
                        2,
                        if bar { accent } else { Color32::WHITE },
                    )
                };
                ui.painter().set(indicator, shape);
            } else if t > 0. {
                ui.painter()
                    .rect_filled(rect, 18, Color32::from_white_alpha((28. * t) as u8));
            }
            let fg = match (selected, filled) {
                (true, true) => INK,
                (true, false) => Color32::WHITE,
                (false, true) => WHITE,
                (false, false) => Color32::from_rgb(196, 196, 202),
            };
            if !icons && i < 5 {
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    PAGES[page],
                    font.clone(),
                    fg,
                );
            } else if style == 2 && selected && i < 5 {
                glyph(
                    ui.painter(),
                    rect.left_center() + vec2(22., 0.),
                    code,
                    16.,
                    fg,
                );
                ui.painter().text(
                    rect.left_center() + vec2(38., 0.),
                    Align2::LEFT_CENTER,
                    PAGES[page],
                    font.clone(),
                    fg,
                );
            } else {
                glyph(ui.painter(), rect.center(), code, 17., fg);
            }
            response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, PAGES[page])
            });
            let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
            let response = if icons || i >= 5 {
                response.on_hover_text(PAGES[page])
            } else {
                response
            };
            if response.clicked() {
                self.page = page;
                self.detail = None;
                self.map = None;
            }
        }
    }
    pub(super) fn rebuild(&mut self) {
        if !self.shelves.dirty {
            return;
        }
        let mut rows: [Vec<Arc<Group>>; 6] = Default::default();
        for g in &self.groups {
            rows[1].push(g.clone());
            rows[g.cat + 2].push(g.clone());
            if !self.hidden.contains(&g.key)
                && self
                    .latest(g)
                    .is_some_and(|(_, p)| p.position_secs >= SHELF_MIN_SECS)
            {
                rows[0].push(g.clone())
            }
        }
        rows[0]
            .sort_by_cached_key(|g| std::cmp::Reverse(self.latest(g).map(|(_, p)| p.updated_at)));
        rows[1].sort_by_key(|g| std::cmp::Reverse(g.added));
        let mut featured = vec![];
        for has_art in [true, false] {
            for g in &rows[1] {
                if featured.len() >= 6 {
                    break;
                }
                if g.files.iter().any(|v| v.available)
                    && self.meta.get(&g.key).is_some_and(|m| m.backdrop.is_some()) == has_art
                {
                    featured.push(g.clone())
                }
            }
        }
        rows[1].truncate(24);
        self.shelves.rows = rows;
        self.shelves.featured = featured;
        self.shelves.filter = None;
        self.shelves.dirty = false;
    }
    fn featured(&mut self, ui: &mut Ui) {
        let count = self.shelves.featured.len();
        if count == 0 {
            ui.add_space(NAV_HEIGHT);
            return;
        }
        let now = ui.input(|i| i.time);
        let idx = self.shelves.slide % count;
        let g = self.shelves.featured[idx].clone();
        let rect = self.hero(ui, &g, true);
        if count > 1 {
            // Decode the next backdrop ahead of time so the cross-fade never blanks.
            let next = &self.shelves.featured[(idx + 1) % count];
            if let Some(path) = self.meta.get(&next.key).and_then(|m| m.backdrop.clone()) {
                let size = self.backdrop_size(ui);
                self.art.load(ui.ctx(), size, Some(&path));
            }
        }
        if count < 2 || !ui.is_rect_visible(rect) {
            return;
        }
        let mut target = None;
        let hovered = ui.rect_contains_pointer(rect);
        if hovered {
            for (dx, code, hint, next) in [
                (
                    26.,
                    icon::CHEVRON_LEFT,
                    "Previous feature",
                    (idx + count - 1) % count,
                ),
                (
                    rect.width() - 26.,
                    icon::CHEVRON_RIGHT,
                    "Next feature",
                    (idx + 1) % count,
                ),
            ] {
                let at = pos2(rect.left() + dx, rect.center().y);
                let mut side = ui.new_child(
                    UiBuilder::new()
                        .id_salt(hint)
                        .max_rect(Rect::from_center_size(at, vec2(38., 38.))),
                );
                if orb(&mut side, code, hint, 38.).clicked() {
                    target = Some(next)
                }
            }
        }
        // Page dots: the current one stretches into a short capsule.
        let y = rect.bottom() - HERO_OVERLAP - 26.;
        let mut x = rect.center().x - ((count - 1) as f32 * 16. + 22.) * 0.5;
        for i in 0..count {
            let grow =
                ui.ctx()
                    .animate_bool_with_time(egui::Id::unique(("dot", i)), i == idx, 0.25);
            let width = 7. + 15. * grow;
            let dot = Rect::from_min_size(pos2(x, y - 3.5), vec2(width, 7.));
            x += width + 9.;
            if ui
                .interact(
                    dot.expand2(vec2(4., 9.)),
                    ui.scope_id().with(("dot", i)),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                target = Some(i)
            }
            ui.painter()
                .rect_filled(dot, 4, Color32::from_white_alpha(90 + (165. * grow) as u8));
        }
        if self.shelves.since == 0. || hovered || !ui.input(|i| i.focused) {
            self.shelves.since = now;
        }
        let wait = 9. - (now - self.shelves.since);
        if wait <= 0. {
            target.get_or_insert((idx + 1) % count);
        }
        if let Some(next) = target {
            self.shelves.previous = idx;
            self.shelves.slide = next;
            self.shelves.changed_at = now;
            self.shelves.since = now;
            ui.ctx().request_repaint();
        } else {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(wait.max(0.01)));
        }
    }
    pub(super) fn hero(&mut self, ui: &mut Ui, g: &Arc<Group>, home: bool) -> Rect {
        let w = ui.available_width();
        let pad = inset(ui);
        let view = ui.ctx().content_rect().height();
        let m = self.meta.get(&g.key).cloned().unwrap_or_default();
        let width = (w * 0.44).clamp(380., 620.).min(w - 2. * pad);
        let short = view < 620.;
        let overview = if m.overview.is_empty() {
            if g.cat == 0 {
                "A movie from your library"
            } else {
                "A series from your library"
            }
        } else {
            &m.overview
        };
        // The home feature previews two lines; details show the whole synopsis.
        let summary = wrapped(
            ui.painter(),
            overview,
            FontId::proportional(15.),
            Color32::from_rgb(210, 210, 214),
            width,
            if home { 2 } else { 60 },
        );
        let logo = self.art.load(ui.ctx(), "w500", m.title_logo.as_deref());
        let heading = if logo.is_some() {
            None
        } else {
            let size = (w * 0.043).clamp(34., if short { 44. } else { 68. });
            Some(wrapped(
                ui.painter(),
                name(g, &m),
                bold(size),
                WHITE,
                width,
                2,
            ))
        };
        let logo_size = logo.as_ref().map(|t| {
            let factor = (width * 0.8 / t.size_vec2().x)
                .min(if short { 82. } else { 140. } / t.size_vec2().y);
            t.size_vec2() * factor
        });
        let title_height = heading
            .as_ref()
            .map_or_else(|| logo_size.map_or(0., |s| s.y), |h| h.size().y);
        let bottom = if home { HERO_OVERLAP + 56. } else { 26. };
        let content = title_height + 16. + 20. + 12. + summary.size().y + 24. + 46.;
        let base = (view * if home { 0.80 } else { 0.72 }).clamp(360., 900.);
        let h = base.max(content + bottom + 92.).round();
        let (allocated, _) = ui.allocate_exact_size(
            vec2(w, if home { h - HERO_OVERLAP } else { h }),
            Sense::hover(),
        );
        let r = Rect::from_min_size(allocated.min, vec2(w, h));
        if !ui.is_rect_visible(r) {
            return r;
        }
        let p = ui.painter().clone();
        let a = ui.visuals().hyperlink_color;
        // Cross-fade from the previous feature; keep it up until the next is ready.
        let elapsed = ui.input(|i| i.time) - self.shelves.changed_at;
        let mut blend = if home {
            ((elapsed / 0.7) as f32).clamp(0., 1.)
        } else {
            1.
        };
        let size = self.backdrop_size(ui);
        let current = self.art.load(ui.ctx(), size, m.backdrop.as_deref());
        if current.is_none() && m.backdrop.is_some() {
            blend = 0.;
        }
        if blend < 1. {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
            if let Some(old) = self.shelves.featured.get(self.shelves.previous).cloned() {
                let path = self.meta.get(&old.key).and_then(|m| m.backdrop.clone());
                if let Some(t) = self.art.load(ui.ctx(), size, path.as_deref()) {
                    picture_anchored(&p, r, &t, 0, Color32::WHITE, 0.3);
                }
            }
        }
        let eased = blend * blend * (3. - 2. * blend);
        if let Some(t) = current {
            picture_anchored(&p, r, &t, 0, Color32::WHITE.gamma_multiply(eased), 0.3);
        } else if m.backdrop.is_none() {
            orbit(&p, r, a, &self.lunar)
        }
        scrim(
            &p,
            r,
            false,
            &[(0., 185), (0.26, 125), (0.50, 36), (0.68, 0)],
        );
        scrim(
            &p,
            r,
            true,
            &[
                (0.48, 0),
                (0.62, 40),
                (0.74, 108),
                (0.85, 188),
                (0.94, 240),
                (1., 255),
            ],
        );
        let eased = if home {
            ((elapsed / 0.45) as f32).clamp(0., 1.)
        } else {
            1.
        };
        let mut fading = p.clone();
        fading.multiply_opacity(eased);
        let left = r.left() + pad;
        let buttons = pos2(left, r.bottom() - bottom - 46.);
        let summary_at = buttons - vec2(0., 24. + summary.size().y);
        let meta_at = summary_at - vec2(0., 12. + 10.);
        let title_bottom = meta_at.y - 10. - 16.;
        if let Some(galley) = heading {
            let at = pos2(left, title_bottom - galley.size().y);
            fading.galley(
                at + vec2(0., 2.),
                galley.clone(),
                Color32::from_black_alpha(120),
            );
            fading.galley(at, galley, WHITE);
        } else if let (Some(t), Some(size)) = (logo, logo_size) {
            picture_tinted(
                &fading,
                Rect::from_min_size(pos2(left, title_bottom - size.y), size),
                &t,
                0,
                Color32::WHITE,
            );
        }
        let mut facts = vec![CATS[g.cat].to_owned()];
        facts.extend(m.genres.iter().take(2).cloned());
        facts.push(year(g, &m));
        if g.cat == 0 {
            if let Some(runtime) = m.runtime {
                facts.push(format!("{} hr {} min", runtime / 60, runtime % 60));
            }
        } else {
            let n = g.files.len();
            facts.push(format!("{n} episode{}", if n == 1 { "" } else { "s" }));
        }
        if m.vote_average > 0. {
            facts.push(format!("★ {:.1}", m.vote_average))
        }
        facts.retain(|s| !s.is_empty());
        let line = wrapped(
            &fading,
            &facts.join("  ·  "),
            medium(13.5),
            SOFT.lerp_to_gamma(WHITE, 0.35),
            width.max(520.).min(w - 2. * pad),
            1,
        );
        fading.galley(pos2(left, meta_at.y - line.size().y * 0.5), line, SOFT);
        fading.galley(summary_at, summary, WHITE);
        let mut row = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_min_size(buttons, vec2(w - 2. * pad, 46.)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        row.spacing_mut().item_spacing.x = 12.;
        let resume = self.latest(g).map(|(v, pos)| {
            let label = if g.cat == 0 {
                "Resume".to_owned()
            } else {
                format!("Resume {}", episode_number(v, Some(&m)))
            };
            (v.item.fingerprint.clone(), pos.position_secs, label)
        });
        let first = g
            .files
            .iter()
            .find(|v| {
                v.available
                    && v.name.season != Some(0)
                    && !self
                        .positions
                        .get(&v.item.fingerprint)
                        .is_some_and(|p| p.completed)
            })
            .or_else(|| g.files.iter().find(|v| v.available));
        if let Some((fp, at, label)) = resume {
            if pill(&mut row, icon::PLAY, &label, true).clicked() {
                self.start(g, &fp, at)
            }
            if !home && orb(&mut row, icon::ROTATE_CCW, "Start over", 46.).clicked() {
                self.start(g, &fp, 0.)
            }
        } else if let Some(v) = first {
            if pill(&mut row, icon::PLAY, "Play", true).clicked() {
                self.start(g, &v.item.fingerprint, 0.)
            }
        } else {
            small(&mut row, "Offline")
        }
        if home {
            if pill(&mut row, icon::INFO, "More info", false).clicked() {
                self.open(g)
            }
        } else if orb(&mut row, icon::ELLIPSIS, "Match or refresh metadata", 46.).clicked() {
            self.match_open = !self.match_open;
        }
        r
    }
    /// Artwork-only tile. Its title appears inside the art on hover or focus.
    pub(super) fn card(
        &mut self,
        ui: &mut Ui,
        g: &Arc<Group>,
        width: f32,
        portrait: bool,
        watch: bool,
    ) {
        let h = (width * if portrait { 1.5 } else { 0.5625 }).round();
        let (slot, response) = ui.allocate_exact_size(vec2(width, h), Sense::click());
        if !ui.is_rect_visible(slot) {
            return;
        }
        let hot = focus(ui, &response, slot, 14);
        // Lift the artwork toward the viewer, like a focused tvOS tile.
        let cover = slot.expand2(vec2(width, h) * 0.022 * hot);
        let m = self.meta.get(&g.key).cloned().unwrap_or_default();
        let mut detail = caption(g, &m);
        let mut progress_info = None;
        let mut still = None;
        let mut left_text = String::new();
        if let Some((v, pos)) = self.latest(g) {
            progress_info = Some((
                v.item.fingerprint.clone(),
                pos.position_secs,
                pos.duration_secs,
            ));
            if watch {
                let season = m.season(v);
                let episode = season
                    .and_then(|sn| m.episodes.get(&sn))
                    .and_then(|e| e.get(&v.name.ep?));
                still = episode.and_then(|ep| ep.still_path.as_deref());
                let left = ((pos.duration_secs - pos.position_secs) / 60.)
                    .ceil()
                    .max(1.);
                left_text = format!("{left:.0} min left");
                detail = if g.cat == 0 {
                    String::new()
                } else {
                    let number = episode_number(v, Some(&m));
                    match episode.map(|e| e.title.as_str()).filter(|s| !s.is_empty()) {
                        Some(title) => format!("{number}  ·  {title}"),
                        None => number,
                    }
                };
            }
        }
        let art = if portrait {
            let size = self.art_size(ui, Kind::Poster, width);
            self.art.load(ui.ctx(), size, m.poster.as_deref())
        } else if let Some(still) = still {
            let size = self.art_size(ui, Kind::Still, width);
            self.art.load(ui.ctx(), size, Some(still))
        } else {
            let size = self.art_size(ui, Kind::Card, width);
            self.art.load(ui.ctx(), size, m.backdrop.as_deref())
        };
        let logo = if portrait {
            None
        } else {
            self.art.load(ui.ctx(), "w500", m.title_logo.as_deref())
        };
        let p = ui.painter().clone();
        let accent = ui.visuals().hyperlink_color;
        if hot > 0. {
            p.add(
                egui::epaint::Shadow {
                    offset: [0, 10],
                    blur: 28,
                    spread: 2,
                    color: Color32::from_black_alpha((220. * hot) as u8),
                }
                .as_shape(cover, 12),
            );
        }
        p.rect_filled(cover, 12, TILE);
        let title = name(g, &m).to_owned();
        let has_art = art.is_some();
        if let Some(t) = art {
            picture(&p, cover, &t, 12)
        } else {
            fade(
                &p,
                cover.shrink(3.),
                accent.gamma_multiply(0.30),
                Color32::TRANSPARENT,
                true,
            );
            let text = wrapped(
                &p,
                &title,
                bold(if portrait { 19. } else { 21. }),
                WHITE,
                cover.width() - 24.,
                3,
            );
            p.galley(cover.center() - text.size() * 0.5, text, WHITE);
        }
        // Posters carry their own lettering; wide stills need the name laid over.
        let labelled = watch || !portrait && has_art;
        let reveal = if labelled { 1. } else { hot };
        if reveal > 0. && (has_art || watch) {
            let mut over = p.clone();
            over.multiply_opacity(reveal);
            let depth = if watch { 92. } else { 70. };
            scrim(
                &over,
                Rect::from_min_max(pos2(cover.left(), cover.bottom() - depth), cover.max)
                    .shrink2(vec2(1., 0.)),
                true,
                &[(0., 0), (0.45, 130), (0.8, 215), (1., 200)],
            );
            let base = cover.bottom() - if watch { 30. } else { 10. };
            let room = cover.width() - 24.;
            let line = (!detail.is_empty() && (watch || hot > 0.5)).then(|| {
                wrapped(
                    &over,
                    &detail,
                    medium(11.5),
                    SOFT.lerp_to_gamma(WHITE, 0.4),
                    room,
                    1,
                )
            });
            let line_height = line.as_ref().map_or(0., |l| l.size().y);
            if let Some(line) = line {
                over.galley(pos2(cover.left() + 12., base - line_height), line, WHITE);
            }
            if let Some(t) = logo {
                let factor = (room * 0.55 / t.size_vec2().x).min(30. / t.size_vec2().y);
                let size = t.size_vec2() * factor;
                picture(
                    &over,
                    Rect::from_min_size(
                        pos2(cover.left() + 12., base - line_height - 3. - size.y),
                        size,
                    ),
                    &t,
                    0,
                );
            } else if has_art {
                let text = wrapped(&over, &title, semi(14.), WHITE, room, 1);
                over.galley(
                    pos2(cover.left() + 12., base - line_height - text.size().y),
                    text,
                    WHITE,
                );
            }
        }
        if let Some((_, at, len)) = &progress_info {
            let ratio = (*at / len.max(1.)) as f32;
            if watch {
                let y = cover.bottom() - 16.;
                play_shape(&p, pos2(cover.left() + 16., y), 10., Color32::WHITE);
                let text = p.layout_no_wrap(left_text, medium(11.5), WHITE);
                let end = cover.right() - 12. - text.size().x;
                p.galley(pos2(end, y - text.size().y * 0.5), text, WHITE);
                progress(
                    &p,
                    Rect::from_min_max(pos2(cover.left() + 27., y - 2.), pos2(end - 10., y + 2.)),
                    ratio,
                );
            } else {
                progress(&p, cover.shrink2(vec2(10., 8.)), ratio);
            }
        }
        p.rect_stroke(
            cover,
            12,
            Stroke::new(1. + hot, Color32::from_white_alpha(22 + (130. * hot) as u8)),
            egui::StrokeKind::Inside,
        );
        response
            .widget_info(|| egui::WidgetInfo::labeled(egui::accesskit::Role::Button, true, &title));
        // Registered after the card, so a click here never plays or opens it.
        let mut dismissed = false;
        if watch {
            let at = Rect::from_center_size(cover.right_top() + vec2(-19., 19.), vec2(28., 28.));
            let close = ui.interact(at, response.id.with("dismiss"), Sense::click());
            if ui.rect_contains_pointer(cover) || close.has_focus() || response.has_focus() {
                glass(&p, at, 255, if close.hovered() { 1. } else { 0. });
                glyph(&p, at.center(), icon::X, 14., WHITE);
            }
            dismissed = close
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("Remove from Continue Watching")
                .clicked();
        }
        if dismissed {
            self.dismiss(&g.key);
        } else if response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
        {
            if let Some((fp, at, _)) = progress_info.filter(|_| watch) {
                self.start(g, &fp, at)
            } else {
                self.open(g)
            }
        }
    }
    pub(super) fn home(&mut self, ui: &mut Ui) {
        self.rebuild();
        if self.groups.is_empty() {
            let pad = inset(ui);
            let (r, _) = ui.allocate_exact_size(
                vec2(ui.available_width(), ui.ctx().content_rect().height() - 8.),
                Sense::hover(),
            );
            orbit(ui.painter(), r, ui.visuals().hyperlink_color, &self.lunar);
            let mut body = ui.new_child(
                UiBuilder::new()
                    .max_rect(Rect::from_min_size(
                        r.left_center() + vec2(pad, -103.),
                        vec2((r.width() * 0.53).max(310.), 260.),
                    ))
                    .layout(Layout::top_down(Align::Min)),
            );
            body.label(
                RichText::new("Your cinema,\nunder one moon.")
                    .font(bold((r.width() * 0.043).clamp(32., 62.))),
            );
            small(&mut body, "Choose a local folder to start your library.");
            body.add_space(16.);
            if pill(&mut body, icon::FOLDER_OPEN, "Choose folders", true).clicked() {
                self.page = 6;
                self.settings_tab = 0;
            }
            return;
        }
        self.featured(ui);
        let pad = inset(ui);
        for i in 0..6 {
            let length = self.shelves.rows[i].len();
            if length == 0 {
                continue;
            }
            let portrait = i == 1;
            let gap = 18.;
            let span = ui.available_width() - pad;
            let columns = if portrait {
                (span / 205.).clamp(3.2, 9.)
            } else {
                (span / 320.).clamp(2.15, 5.4)
            };
            let width = (span / (columns.floor() + 0.3) - gap).floor();
            ui.horizontal(|ui| {
                ui.add_space(pad);
                let name = match i {
                    0 => "Continue Watching",
                    1 => "Recently Added",
                    _ => PAGES[i],
                };
                let mut open = ui
                    .add(
                        egui::Label::new(RichText::new(name).font(semi(20.)))
                            .selectable(false)
                            .sense(Sense::click()),
                    )
                    .clicked();
                if i >= 2 {
                    open |= tool(ui, icon::CHEVRON_RIGHT, "Open category", 26.).clicked();
                }
                if open && i >= 2 {
                    self.page = i;
                }
            });
            let cover = (width * if portrait { 1.5 } else { 0.5625 }).round();
            let height = cover + 24.;
            let memory = egui::Id::unique(("shelf-step", i));
            let step = ui.data_mut(|d| d.remove_temp::<f32>(memory)).unwrap_or(0.);
            let out = shelf_scroll(i, height).show_viewport(ui, |ui, v| {
                ui.set_min_size(vec2(2. * pad + (width + gap) * length as f32 - gap, height));
                if step != 0. {
                    ui.scroll_with_delta(vec2(step * (width + gap) * columns.floor(), 0.))
                }
                let start = ((v.left() - pad) / (width + gap)).floor().max(0.) as usize;
                let end = ((v.right() - pad) / (width + gap)).ceil() as usize;
                for j in start..end.min(length) {
                    let g = self.shelves.rows[i][j].clone();
                    let mut card = ui.new_child(
                        UiBuilder::new()
                            .id_salt((i, j))
                            .max_rect(Rect::from_min_size(
                                ui.max_rect().min + vec2(pad + j as f32 * (width + gap), 12.),
                                vec2(width, height - 24.),
                            ))
                            .layout(Layout::top_down(Align::Min)),
                    );
                    self.card(&mut card, &g, width, portrait, i == 0);
                }
            });
            // Paging arrows appear at the edges only while pointing at a row.
            let view = out.inner_rect;
            if ui.rect_contains_pointer(view) {
                let offset = out.state.clamped_offset().x;
                for (show, x, code, hint, dir) in [
                    (
                        offset > 1.,
                        view.left() + 26.,
                        icon::CHEVRON_LEFT,
                        "Scroll left",
                        1.,
                    ),
                    (
                        offset + view.width() < out.content_size.x - 1.,
                        view.right() - 26.,
                        icon::CHEVRON_RIGHT,
                        "Scroll right",
                        -1.,
                    ),
                ] {
                    if !show {
                        continue;
                    }
                    let at = pos2(x, view.top() + 12. + cover * 0.5);
                    let mut arrow = ui.new_child(
                        UiBuilder::new()
                            .id_salt((i, hint))
                            .max_rect(Rect::from_center_size(at, vec2(40., 40.))),
                    );
                    if orb(&mut arrow, code, hint, 40.).clicked() {
                        ui.data_mut(|d| d.insert_temp(memory, dir as f32));
                        ui.ctx().request_repaint();
                    }
                }
            }
            ui.add_space(8.);
        }
    }
}

fn shelf_scroll(i: usize, height: f32) -> ScrollArea {
    ScrollArea::horizontal()
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .id_salt(("shelf", i))
        .max_height(height)
        .auto_shrink([false, false])
}

#[test]
fn horizontal_shelf_preserves_swipe_offset_without_a_scrollbar() {
    let ctx = egui::Context::default();
    for _ in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0., 0.), vec2(680., 475.))),
            ..Default::default()
        };
        let output = ctx.run_ui(input, |ui| {
            let shelf = shelf_scroll(1, 180.)
                .horizontal_scroll_offset(210.)
                .show_viewport(ui, |ui, _| {
                    ui.set_min_size(vec2(1600., 180.));
                });
            assert!((shelf.state.clamped_offset().x - 210.).abs() < 1.);
        });
        // An empty shelf viewport must never paint a scroll track or thumb.
        assert!(!output.shapes.iter().any(|s| matches!(&s.shape,egui::Shape::Rect(rect) if rect.rect.width()>80. && rect.rect.height()<20.)));
    }
}
