//! Borderless window presentation shared by the library and the player.
use super::*;
use egui::viewport::ResizeDirection;
use egui::{CursorIcon, ViewportCommand};

pub(super) struct Screen {
    /// Whether the window currently covers the whole monitor.
    pub full: bool,
    /// Set by playback so the next frame can switch with a live context.
    pub request: Option<bool>,
    /// Presentation to restore when playback ends.
    pub before_play: Option<bool>,
    native: bool,
    started: bool,
    pinned: bool,
    retried: f64,
}
impl Screen {
    pub fn new(native: bool) -> Self {
        Self {
            full: false,
            request: None,
            before_play: None,
            native,
            started: false,
            pinned: false,
            retried: 0.,
        }
    }
}
impl ValorShellApp {
    pub(super) fn set_fullscreen(&mut self, ctx: &egui::Context, on: bool) {
        if self.screen.full == on {
            return;
        }
        self.screen.full = on;
        self.screen.retried = ctx.input(|i| i.time);
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(on));
        if on {
            compositor_row(ctx);
        }
        ctx.request_repaint();
    }
    /// Runs once per frame: startup presentation, pending requests and F11.
    pub(super) fn present(&mut self, ctx: &egui::Context) {
        if !self.screen.started && self.screen.native {
            // Wait for the monitor size so the compositor row is applied at once.
            let ready = ctx.input(|i| i.viewport().monitor_size.is_some() || i.time > 1.);
            if ready {
                self.screen.started = true;
                if self.prefs.immersive {
                    self.set_fullscreen(ctx, true);
                }
            } else {
                ctx.request_repaint();
            }
        }
        if let Some(on) = self.screen.request.take() {
            self.set_fullscreen(ctx, on);
        }
        // The player handles its own F and F11 keys.
        if self.playing.is_none() && ctx.input(|i| i.key_pressed(Key::F11)) {
            self.set_fullscreen(ctx, !self.screen.full);
        }
        if ctx.input(|i| i.key_pressed(Key::F10)) {
            self.screen.pinned = !self.screen.pinned;
        }
        // Restoring from the taskbar or moving monitors can drop the extra row.
        #[cfg(windows)]
        if self.screen.full {
            let (now, lost) = ctx.input(|i| {
                let v = i.viewport();
                let lost = v.minimized != Some(true)
                    && v.focused == Some(true)
                    && matches!((v.inner_rect, v.monitor_size),
                        (Some(inner), Some(size)) if inner.height() < size.y + 0.5 / i.pixels_per_point);
                (i.time, lost)
            });
            if lost && now - self.screen.retried > 2. {
                self.screen.retried = now;
                compositor_row(ctx);
            }
        }
    }
    /// The part of the window that is actually on the monitor.
    pub(super) fn visible_rect(&self, ui: &Ui) -> Rect {
        let mut rect = ui.max_rect();
        if self.screen.full {
            if let Some(size) = ui.ctx().input(|i| i.viewport().monitor_size) {
                rect.max.y = rect.bottom().min(rect.top() + size.y);
            }
        }
        rect
    }
    /// Minimise, window mode and close: invisible until the pointer meets the top edge.
    pub(super) fn window_controls(&mut self, ctx: &egui::Context) {
        let screen = ctx.content_rect();
        let size = vec2(132., 44.);
        let area = Rect::from_min_size(pos2(screen.right() - size.x - 8., screen.top() + 6.), size);
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let shown_id = egui::Id::unique("window-controls-open");
        let was = ctx.data(|d| d.get_temp::<bool>(shown_id)).unwrap_or(false);
        let near = pointer
            .is_some_and(|p| p.y <= screen.top() + 5. || was && area.expand(10.).contains(p));
        let open = near || self.screen.pinned;
        ctx.data_mut(|d| d.insert_temp(shown_id, open));
        if !self.screen.full {
            self.window_edges(ctx, screen);
        }
        let t = ctx.animate_bool_with_time(egui::Id::unique("window-controls"), open, 0.16);
        if t <= 0. {
            return;
        }
        let full = self.screen.full;
        let mut command = None;
        let mut toggle = false;
        egui::Area::new(egui::Id::unique("window-controls-area"))
            .order(egui::Order::Foreground)
            .fixed_pos(area.min - vec2(0., (1. - t) * 14.))
            .show(ctx, |ui| {
                ui.set_opacity(t);
                let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
                glass(ui.painter(), rect, 22, 0.);
                for (i, hint) in ["Minimize", "Full screen or window  F11", "Close  Alt+F4"]
                    .into_iter()
                    .enumerate()
                {
                    let at = Rect::from_center_size(
                        pos2(rect.left() + 24. + i as f32 * 42., rect.center().y),
                        vec2(36., 36.),
                    );
                    let r = ui.interact(at, ui.scope_id().with(i), Sense::click());
                    let hot = focus(ui, &r, at, 18);
                    let p = ui.painter();
                    let fill = if i == 2 {
                        Color32::from_rgb(196, 43, 58).gamma_multiply(hot)
                    } else {
                        Color32::from_white_alpha((hot * 36.) as u8)
                    };
                    p.circle_filled(at.center(), 18., fill);
                    match i {
                        0 => {
                            p.line_segment(
                                [at.center() - vec2(7., 0.), at.center() + vec2(7., 0.)],
                                Stroke::new(1.6, WHITE),
                            );
                        }
                        1 => glyph(
                            p,
                            at.center(),
                            if full { icon::MINIMIZE } else { icon::MAXIMIZE },
                            15.,
                            WHITE,
                        ),
                        _ => glyph(p, at.center(), icon::X, 17., WHITE),
                    }
                    if r.on_hover_text(hint).clicked() {
                        match i {
                            0 => command = Some(ViewportCommand::Minimized(true)),
                            1 => toggle = true,
                            _ => command = Some(ViewportCommand::Close),
                        }
                    }
                }
            });
        if toggle {
            self.screen.pinned = false;
            self.set_fullscreen(ctx, !full);
            // A choice made during playback becomes the state restored afterwards.
            if self.playing.is_some() {
                self.screen.before_play = Some(!full);
            }
        }
        if let Some(command) = command {
            if matches!(command, ViewportCommand::Close) {
                self.checkpoint();
            }
            ctx.send_viewport_cmd(command);
        }
    }
    /// A borderless window needs its own drag strip and resize edges.
    fn window_edges(&mut self, ctx: &egui::Context, screen: Rect) {
        let maximized = ctx.input(|i| i.viewport().maximized == Some(true));
        let (pointer, pressed, double) = ctx.input(|i| {
            (
                i.pointer.hover_pos(),
                i.pointer.primary_pressed(),
                i.pointer
                    .button_double_clicked(egui::PointerButton::Primary),
            )
        });
        let Some(p) = pointer else { return };
        if !maximized {
            let edge = 6.;
            let (w, e) = (p.x < screen.left() + edge, p.x > screen.right() - edge);
            let (n, s) = (p.y < screen.top() + edge, p.y > screen.bottom() - edge);
            use ResizeDirection as D;
            let direction = match (n, s, w, e) {
                (true, _, true, _) => Some((D::NorthWest, CursorIcon::ResizeNwSe)),
                (true, _, _, true) => Some((D::NorthEast, CursorIcon::ResizeNeSw)),
                (_, true, true, _) => Some((D::SouthWest, CursorIcon::ResizeNeSw)),
                (_, true, _, true) => Some((D::SouthEast, CursorIcon::ResizeNwSe)),
                (true, ..) => Some((D::North, CursorIcon::ResizeVertical)),
                (_, true, ..) => Some((D::South, CursorIcon::ResizeVertical)),
                (_, _, true, _) => Some((D::West, CursorIcon::ResizeHorizontal)),
                (_, _, _, true) => Some((D::East, CursorIcon::ResizeHorizontal)),
                _ => None,
            };
            if let Some((direction, cursor)) = direction {
                ctx.set_cursor_icon(cursor);
                if pressed {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
                }
                return;
            }
        }
        // The top strip above the navigation moves the window.
        let strip = p.y < screen.top() + 17. && p.x < screen.right() - home::CONTROLS_WIDTH;
        if strip && double {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
        } else if strip && pressed {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
    }
}
/// A monitor-sized WGL window can switch to direct presentation and freeze on
/// some Windows drivers. One extra physical row keeps desktop composition.
#[allow(unused_variables)]
fn compositor_row(ctx: &egui::Context) {
    #[cfg(windows)]
    if let Some(size) = ctx.input(|i| i.viewport().monitor_size) {
        ctx.send_viewport_cmd(ViewportCommand::InnerSize(
            size + vec2(0., 1. / ctx.pixels_per_point()),
        ));
    }
}
