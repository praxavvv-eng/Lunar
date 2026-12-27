use super::*;
pub(super) struct Edit {
    fp: String,
    sn: u32,
    en: u32,
    fetched: HashSet<u32>,
    failed: bool,
}
impl Edit {
    pub fn new(fp: &str, sn: u32, en: u32) -> Self {
        Self {
            fp: fp.into(),
            sn,
            en,
            fetched: Default::default(),
            failed: false,
        }
    }
    fn conflict(&self, g: &Group, info: &TmdbSeriesInfo) -> bool {
        g.files.iter().any(|v| {
            v.item.fingerprint != self.fp
                && info.season(v) == Some(self.sn)
                && v.name
                    .ep
                    .is_some_and(|n| (n..=v.name.end.unwrap_or(n)).contains(&self.en))
        })
    }
}
impl ValorShellApp {
    pub(super) fn mapping(&mut self, ui: &Ui, g: &Group, info: &TmdbSeriesInfo) {
        let Some(mut edit) = self.map.take() else {
            return;
        };
        let Some(v) = g.files.iter().find(|v| v.item.fingerprint == edit.fp) else {
            return;
        };
        let mut close = false;
        let ctx = ui.ctx();
        let modal = egui::Modal::new(egui::Id::unique("map-episode"))
            .frame(
                Frame::new()
                    .fill(ui.visuals().window_fill)
                    .inner_margin(22)
                    .corner_radius(21)
                    .stroke(ui.visuals().window_stroke),
            )
            .backdrop_color(Color32::from_black_alpha(178))
            .show(ctx, |ui| {
                ui.set_width(442.);
                ui.label(RichText::new("Map episode").font(semi(21.)));
                ui.add(
                    egui::Label::new(
                        RichText::new(if info.name.is_empty() {
                            &g.title
                        } else {
                            &info.name
                        })
                        .font(medium(15.)),
                    )
                    .truncate(),
                );
                let file = Path::new(&v.item.file_path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy();
                ui.add(egui::Label::new(RichText::new(file.as_ref()).color(SOFT)).truncate())
                    .on_hover_text(file.as_ref());
                small(ui, format!("Current   {}", episode_number(v, Some(info))));
                ui.add_space(5.);
                let mut seasons = info
                    .seasons
                    .keys()
                    .chain(info.episodes.keys())
                    .copied()
                    .collect::<Vec<_>>();
                seasons.extend([0, edit.sn]);
                seasons.sort_unstable();
                seasons.dedup();
                let label = |sn| {
                    if sn == 0 {
                        "Specials".to_owned()
                    } else {
                        format!("Season {sn}")
                    }
                };
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("season")
                        .width(131.)
                        .selected_text(label(edit.sn))
                        .show_ui(ui, |ui| {
                            for sn in seasons {
                                if ui.selectable_value(&mut edit.sn, sn, label(sn)).changed() {
                                    edit.en = 1;
                                }
                            }
                        });
                    let rows = info.episodes.get(&edit.sn);
                    egui::ComboBox::from_id_salt("episode")
                        .width(292.)
                        .selected_text(format!("Episode {}", edit.en))
                        .show_ui(ui, |ui| {
                            ui.set_max_width(290.);
                            if let Some(rows) = rows {
                                for (n, ep) in rows {
                                    ui.selectable_value(
                                        &mut edit.en,
                                        *n,
                                        format!("{n}    {}", ep.title),
                                    );
                                }
                            } else if let Some(count) = info.seasons.get(&edit.sn) {
                                for n in 1..=(*count).min(9999) {
                                    ui.selectable_value(&mut edit.en, n, format!("Episode {n}"));
                                }
                            } else {
                                small(ui, "Enter the numbers below");
                            }
                        });
                });
                if info.tmdb_id > 0
                    && info.seasons.contains_key(&edit.sn)
                    && !info.episodes.contains_key(&edit.sn)
                    && edit.fetched.insert(edit.sn)
                {
                    let _ = self
                        .send
                        .send(Request::Season(g.key.clone(), info.tmdb_id, edit.sn));
                }
                ui.horizontal(|ui| {
                    small(ui, "Manual");
                    ui.label("Season");
                    ui.add(egui::DragValue::new(&mut edit.sn).range(0..=999));
                    ui.label("Episode");
                    ui.add(egui::DragValue::new(&mut edit.en).range(0..=9999));
                });
                let ep = info
                    .episodes
                    .get(&edit.sn)
                    .and_then(|rows| rows.get(&edit.en));
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(112., 63.), Sense::hover());
                    ui.painter().rect_filled(r, 9, TILE);
                    if let Some(t) = self.art.image(
                        ui,
                        ImageKind::Still,
                        112.,
                        self.prefs.high_art,
                        ep.and_then(|ep| ep.still_path.as_deref()),
                    ) {
                        picture(ui.painter(), r, &t, 9);
                    } else {
                        glyph(ui.painter(), r.center(), icon::CLAPPERBOARD, 20., SOFT);
                    }
                    ui.vertical(|ui| {
                        small(ui, format!("{}   ·   Episode {}", label(edit.sn), edit.en));
                        ui.add(
                            egui::Label::new(
                                ep.map(|e| e.title.as_str())
                                    .filter(|s| !s.is_empty())
                                    .unwrap_or("Manual mapping"),
                            )
                            .truncate(),
                        );
                    });
                });
                let problem = if edit.en == 0 {
                    Some("Episode must be at least 1.")
                } else if edit.conflict(g, info) {
                    Some("Another file is already mapped to this episode.")
                } else {
                    None
                };
                if let Some(msg) = problem.or(edit.failed.then_some("Could not save mapping.")) {
                    ui.colored_label(Color32::from_rgb(255, 166, 151), msg);
                }
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled_ui(problem.is_none(), |ui| primary(ui, "Save mapping"))
                        .inner
                        .clicked()
                    {
                        if self
                            .db
                            .set_kv(
                                &format!("episode/{}", edit.fp),
                                &format!("[{},{}]", edit.sn, edit.en),
                            )
                            .is_ok()
                        {
                            self.season = Some(edit.sn);
                            if let Some(group) = self.groups.iter_mut().find(|x| x.key == g.key) {
                                let group = Arc::make_mut(group);
                                if let Some(file) = group
                                    .files
                                    .iter_mut()
                                    .find(|v| v.item.fingerprint == edit.fp)
                                {
                                    file.name.season = Some(edit.sn);
                                    file.name.ep = Some(edit.en);
                                    file.name.end = None;
                                }
                                group
                                    .files
                                    .sort_by_key(|v| (v.name.season.unwrap_or(1), v.name.ep));
                                self.shelves.dirty = true;
                            }
                            self.refresh();
                            close = true;
                        } else {
                            edit.failed = true;
                        }
                    }
                    if ui.button("Cancel").clicked() {
                        close = true;
                    }
                });
            });
        if !close && !modal.should_close() {
            self.map = Some(edit);
        }
    }
}
pub(super) fn about(ui: &mut Ui, g: &Group, m: &TmdbSeriesInfo) {
    ui.add_space(24.);
    ui.label(RichText::new("About").font(semi(20.)));
    ui.add_space(6.);
    let title = if m.name.is_empty() { &g.title } else { &m.name };
    let mut rows = vec![("Title", title.clone())];
    if m.original != *title {
        rows.push(("Original title", m.original.clone()));
    }
    rows.push((
        if g.cat == 0 {
            "Released"
        } else {
            "First aired"
        },
        if m.date.is_empty() {
            m.release_year.clone()
        } else {
            m.date.clone()
        },
    ));
    rows.push(("Genres", m.genres.join(", ")));
    if m.vote_average > 0. {
        rows.push(("TMDB score", format!("{:.1} / 10", m.vote_average)));
    }
    if let Some(c) = &m.certification {
        rows.push(("Certification", c.clone()));
    }
    if let Some(n) = m.runtime.filter(|n| *n > 0) {
        rows.push((
            if g.cat == 0 {
                "Runtime"
            } else {
                "Episode runtime"
            },
            format!("{n} min"),
        ));
    }
    rows.push(("Original language", m.language.clone()));
    rows.push(("Country of origin", m.countries.join(", ")));
    if g.cat != 0 {
        if m.total_seasons > 0 {
            rows.push(("Seasons", m.total_seasons.to_string()));
        }
        if m.total_episodes > 0 {
            rows.push(("Episodes on TMDB", m.total_episodes.to_string()));
        }
        rows.push((
            "Available locally",
            format!(
                "{} episodes",
                g.files
                    .iter()
                    .filter(|v| v.available)
                    .map(|v| 1 + v
                        .name
                        .end
                        .unwrap_or_default()
                        .saturating_sub(v.name.ep.unwrap_or_default()))
                    .sum::<u32>()
            ),
        ));
    }
    let cols = if ui.available_width() > 960. { 3 } else { 2 };
    let width = (ui.available_width() - 20. * (cols as f32 - 1.)) / cols as f32;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(20., 16.);
        for (key, value) in rows.into_iter().filter(|(_, s)| !s.is_empty()) {
            ui.vertical(|ui| {
                ui.set_width(width);
                small(ui, key);
                ui.add(egui::Label::new(RichText::new(value).font(medium(14.))).wrap());
            });
        }
    });
}
