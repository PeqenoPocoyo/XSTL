//! XSTL Modern Theme — Xbox OS inspirado com toque moderno
//!
//! Gradientes, glassmorphism, curvas XL, glow, transparência.
//! Inspirado no Xbox Dashboard + Apple/EGO browser + fluent design.

use serde::{Deserialize, Serialize};

/// Paleta Xbox-modern
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XstlTheme {
    // Fundos (gradiente vertical, escuro)
    pub bg_top: [u8; 4],         // #0B0E14 — topo
    pub bg_bottom: [u8; 4],      // #05070B — base
    pub bg_glass: [u8; 4],       // rgba(255,255,255,0.045) — glass
    pub bg_glass_hi: [u8; 4],    // rgba(255,255,255,0.10) — glass hover

    // Accents (Xbox green → Microsoft blue)
    pub accent_gradient: ([u8; 3], [u8; 3]),
    pub accent_glow: [u8; 4],    // brilho do accent

    // Texto
    pub text_primary: [u8; 4],
    pub text_secondary: [u8; 4],
    pub text_tertiary: [u8; 4],

    // Estados
    pub success: [u8; 4],
    pub warning: [u8; 4],
    pub error: [u8; 4],
    pub locked: [u8; 4],         // ícone de bloqueio

    // Tipografia
    pub font_family: String,
    pub font_size_xs: f32,
    pub font_size_sm: f32,
    pub font_size_md: f32,
    pub font_size_lg: f32,
    pub font_size_xl: f32,
    pub font_size_2xl: f32,
    pub font_size_3xl: f32,

    // Curvas XL (arredondamento estilo tiles Xbox)
    pub radius_card: f32,        // 20px
    pub radius_sm: f32,          // 10px
    pub radius_pill: f32,        // 999px

    // Espaçamento
    pub spacing_xs: f32,
    pub spacing_sm: f32,
    pub spacing_md: f32,
    pub spacing_lg: f32,
    pub spacing_xl: f32,
    pub spacing_2xl: f32,
}

impl Default for XstlTheme {
    fn default() -> Self {
        Self {
            bg_top: [11, 14, 20, 255],        // #0B0E14
            bg_bottom: [5, 7, 11, 255],        // #05070B
            bg_glass: [255, 255, 255, 12],     // 4.5% white
            bg_glass_hi: [255, 255, 255, 26],  // 10% white (hover)

            accent_gradient: ([16, 200, 120], [0, 120, 212]),
            accent_glow: [16, 200, 120, 60],

            text_primary: [240, 243, 248, 255],
            text_secondary: [155, 163, 178, 255],
            text_tertiary: [100, 108, 122, 255],

            success: [48, 209, 88, 255],
            warning: [255, 206, 32, 255],
            error: [255, 69, 58, 255],
            locked: [255, 206, 32, 200],

            font_family: "Segoe UI Variable, SF Pro Display, Inter, system-ui".to_string(),
            font_size_xs: 11.0,
            font_size_sm: 13.0,
            font_size_md: 15.0,
            font_size_lg: 18.0,
            font_size_xl: 24.0,
            font_size_2xl: 32.0,
            font_size_3xl: 44.0,

            radius_card: 20.0,
            radius_sm: 10.0,
            radius_pill: 999.0,

            spacing_xs: 6.0,
            spacing_sm: 10.0,
            spacing_md: 16.0,
            spacing_lg: 24.0,
            spacing_xl: 36.0,
            spacing_2xl: 56.0,
        }
    }
}

impl XstlTheme {
    /// Cores do gradiente accent como egui::Color32
    pub fn accent_colors(&self) -> (egui::Color32, egui::Color32) {
        (
            egui::Color32::from_rgb(self.accent_gradient.0[0], self.accent_gradient.0[1], self.accent_gradient.0[2]),
            egui::Color32::from_rgb(self.accent_gradient.1[0], self.accent_gradient.1[1], self.accent_gradient.1[2]),
        )
    }

    /// Aplica o tema ao estilo do egui
    pub fn apply(&self, style: &mut egui::Style) {
        style.visuals.dark_mode = true;
        style.visuals.panel_fill = egui::Color32::TRANSPARENT; // gradiente desenhado manualmente
        style.visuals.window_fill = egui::Color32::TRANSPARENT;
        style.visuals.faint_bg_color = egui::Color32::from_rgba_premultiplied(255, 255, 255, 14);
        style.visuals.extreme_bg_color = egui::Color32::from_rgba_premultiplied(0, 0, 0, 120);
        style.visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgba_premultiplied(255, 255, 255, 12);
        style.visuals.widgets.noninteractive.weak_bg_fill = egui::Color32::from_rgba_premultiplied(255, 255, 255, 8);
        style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgba_premultiplied(255, 255, 255, 26);
        style.visuals.widgets.active.bg_fill = egui::Color32::from_rgba_premultiplied(16, 200, 120, 40);
        style.visuals.selection.bg_fill = egui::Color32::from_rgba_premultiplied(16, 200, 120, 60);
        style.visuals.widgets.inactive.weak_bg_fill = egui::Color32::from_rgba_premultiplied(255, 255, 255, 6);
        style.visuals.widgets.open.weak_bg_fill = egui::Color32::from_rgba_premultiplied(255, 255, 255, 10);

        // Curvas
        style.visuals.widgets.active.rounding = egui::Rounding::same(self.radius_sm);
        style.visuals.widgets.hovered.rounding = egui::Rounding::same(self.radius_sm);
        style.visuals.widgets.noninteractive.rounding = egui::Rounding::same(self.radius_sm);
    }

    /// Desenha o fundo com gradiente vertical
    pub fn draw_background(&self, ctx: &egui::Context) {
        let screen = ctx.screen_rect();
        let top = egui::Color32::from_rgba_unmultiplied(self.bg_top[0], self.bg_top[1], self.bg_top[2], self.bg_top[3]);
        let bottom = egui::Color32::from_rgba_unmultiplied(self.bg_bottom[0], self.bg_bottom[1], self.bg_bottom[2], self.bg_bottom[3]);

        egui::Area::new("bg".into())
            .fixed_pos(egui::pos2(0.0, 0.0))
            .order(egui::Order::Background)
            .show(ctx, |ui| {
                let rect = egui::Rect::from_min_size(screen.min, screen.size());
                let painter = ui.painter();
                // Gradiente vertical
                let mesh = egui::Mesh {
                    indices: vec![0, 1, 2, 2, 3, 0],
                    vertices: vec![
                        egui::epaint::Vertex { pos: rect.left_top(), uv: egui::epaint::WHITE_UV, color: top },
                        egui::epaint::Vertex { pos: rect.right_top(), uv: egui::epaint::WHITE_UV, color: top },
                        egui::epaint::Vertex { pos: rect.right_bottom(), uv: egui::epaint::WHITE_UV, color: bottom },
                        egui::epaint::Vertex { pos: rect.left_bottom(), uv: egui::epaint::WHITE_UV, color: bottom },
                    ],
                    texture_id: egui::TextureId::default(),
                };
                painter.add(egui::Shape::mesh(mesh));
            });
    }

    /// Card de glass (borda arredondada, fundo translúcido, opcionalmente com glow)
    pub fn card(&self, ui: &mut egui::Ui, rounding: f32, fill: Option<egui::Color32>, stroke_color: Option<egui::Color32>, glow: bool) {
        let rect = ui.available_rect_before_wrap();
        let rounding = egui::Rounding::same(rounding);
        let fill = fill.unwrap_or_else(|| egui::Color32::from_rgba_unmultiplied(self.bg_glass[0], self.bg_glass[1], self.bg_glass[2], self.bg_glass[3]));
        let stroke = stroke_color.map(|c| egui::Stroke::new(1.0, c))
            .unwrap_or_else(|| egui::Stroke::new(1.0, egui::Color32::from_rgba_unmultiplied(255, 255, 255, 22)));

        ui.painter().add(egui::Shape::rect_stroke(rect, rounding.nw, stroke));

    }
}