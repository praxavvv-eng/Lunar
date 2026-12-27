use super::*;
use egui::ViewportCommand as Window;

#[derive(Default)]
pub(super) struct Presentation {
    pub full: bool,
    pub library_full: bool,
    started: bool,
    revealed: bool,
    keyboard: bool,
}
impl Presentation {
    pub fn enter_player(&mut self, ctx: &egui::Context) {
        self.library_full = self.full;
        self.keyboard = false;
        self.revealed = false;
        self.set(ctx, true);
    }
    pub fn exit_player(&mut self, ctx: &egui::Context) {
        self.set(ctx, self.library_full);
    }
    pub fn init(&mut self, ctx: &egui::Context) {
        if !self.started {
            self.started = true;
            self.set(ctx, true);
        }
    }
    pub fn set(&mut self, ctx: &egui::Context, full: bool) {
        if self.full == full {
            return;
        }
        self.full = full;
        ctx.send_viewport_cmd(Window::Fullscreen(full));
        // Keep WGL in composed presentation. The video viewport excludes this extra pixel.
        #[cfg(windows)]
        if full {
            if let Some(size) = ctx.input(|i| i.viewport().monitor_size) {
                ctx.send_viewport_cmd(Window::InnerSize(
                    size + vec2(0., 1. / ctx.pixels_per_point()),
                ));
            }
        }
        ctx.request_repaint();
    }
}
fn resize(ui: &Ui, b: Rect) {
    use egui::{CursorIcon::*, ResizeDirection::*};
    let Some(pos) = ui.input(|i| i.pointer.hover_pos()) else {
        return;
    };
    let x = if pos.x < b.left() + 6. {
        -1
    } else if pos.x > b.right() - 6. {
        1
    } else {
        0
    };
    let y = if pos.y < b.top() + 6. {
        -1
    } else if pos.y > b.bottom() - 6. {
        1
    } else {
        0
    };
    let (direction, cursor) = match (x, y) {
        (-1, -1) => (NorthWest, ResizeNwSe),
        (1, 1) => (SouthEast, ResizeNwSe),
        (-1, 1) => (SouthWest, ResizeNeSw),
        (1, -1) => (NorthEast, ResizeNeSw),
        (-1, 0) => (West, ResizeHorizontal),
        (1, 0) => (East, ResizeHorizontal),
        (0, -1) => (North, ResizeVertical),
        (0, 1) => (South, ResizeVertical),
        _ => return,
    };
    ui.ctx().set_cursor_icon(cursor);
    if ui.input(|i| i.pointer.primary_pressed()) {
        ui.ctx().send_viewport_cmd(Window::BeginResize(direction));
    }
}
impl ValorShellApp {
    pub(super) fn chrome(&mut self, ui: &mut Ui) {
        if self.map.is_some() || egui::Popup::is_any_open(ui.ctx()) {
            return;
        }
        let b = ui.max_rect();
        let ctx = &ui.ctx().clone();
        let state = &mut self.presentation;
        let player = self.playing.is_some();
        if !player && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::F11)) {
            state.set(ctx, !state.full);
        }
        if !state.full {
            resize(ui, b);
            let drag = Rect::from_min_max(b.min + vec2(7., 6.), b.right_top() + vec2(-152., 19.));
            if ui
                .interact(drag, ui.scope_id().with("title-drag"), Sense::drag())
                .drag_started()
            {
                ctx.send_viewport_cmd(Window::StartDrag);
            }
        }
        if player && state.full {
            return;
        }
        let bar = Rect::from_min_size(b.right_top() + vec2(-143., 8.), vec2(134., 38.));
        let hot = Rect::from_min_size(b.right_top() + vec2(-160., 0.), vec2(160., 9.));
        let keyboard = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::F10));
        if keyboard {
            state.keyboard = !state.keyboard;
        }
        if ctx.input(|i| i.pointer.any_pressed() || !i.focused) {
            state.keyboard = false;
        }
        state.revealed = ctx.input(|i| {
            i.pointer.hover_pos().is_some_and(|pt| {
                hot.contains(pt) || (state.revealed && bar.expand(10.).contains(pt))
            })
        });
        let open = state.keyboard || state.revealed;
        let alpha = ctx.animate_bool_with_time(egui::Id::unique("window-overlay"), open, 0.13);
        if alpha == 0. {
            return;
        }
        if open {
            ctx.set_cursor_icon(egui::CursorIcon::Default);
        }
        let mut overlay = ui.new_child(UiBuilder::new().id_salt("window-overlay").max_rect(bar));
        overlay.multiply_opacity(alpha);
        glass(overlay.painter(), bar, 19, 0.);
        for (j, hint) in ["Minimize", "Toggle fullscreen · F11", "Close · Alt+F4"]
            .iter()
            .enumerate()
        {
            let c = bar.left_center() + vec2(24. + 43. * j as f32, 0.);
            let area = Rect::from_center_size(c, vec2(36., 32.));
            let response = overlay.interact(
                area,
                overlay.scope_id().with(j),
                if open { Sense::click() } else { Sense::hover() },
            );
            if keyboard && state.keyboard && j == 0 {
                response.request_focus();
            }
            let paint = overlay.painter();
            if response.hovered() || response.has_focus() {
                paint.rect_filled(
                    area,
                    16,
                    if j == 2 {
                        Color32::from_rgb(183, 44, 63)
                    } else {
                        Color32::from_white_alpha(34)
                    },
                );
            }
            if j == 0 {
                paint.hline((c.x - 6.)..=(c.x + 6.), c.y, Stroke::new(1.5, WHITE));
            } else {
                glyph(
                    paint,
                    c,
                    if j == 2 {
                        icon::X
                    } else if state.full {
                        icon::MINIMIZE
                    } else {
                        icon::MAXIMIZE
                    },
                    16.,
                    WHITE,
                );
            }
            if open && response.on_hover_text(*hint).clicked() {
                state.keyboard = false;
                match j {
                    0 => ctx.send_viewport_cmd(Window::Minimized(true)),
                    1 => state.set(ctx, !state.full),
                    _ => ctx.send_viewport_cmd(Window::Close),
                }
            }
        }
    }
}

#[test]
fn presentation_restores_both_modes() {
    let ctx = egui::Context::default();
    let mut state = Presentation::default();
    for library in [true, false, true, false] {
        let out = ctx.run_ui(Default::default(), |_| {
            state.full = library;
            state.enter_player(&ctx);
            assert!(state.full);
            state.set(&ctx, true);
            state.exit_player(&ctx);
            assert_eq!(state.full, library);
        });
        let switches = out.viewport_output[&egui::ViewportId::ROOT]
            .commands
            .iter()
            .filter(|c| matches!(c, Window::Fullscreen(_)))
            .count();
        assert_eq!(switches, if library { 0 } else { 2 });
    }
}
