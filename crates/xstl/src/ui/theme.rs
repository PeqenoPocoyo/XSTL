//! XSTL Theme — cores sólidas, sem bugs de translucidez
//! Xbox-OS inspirado, escuro, limpo.


#[derive(Debug, Clone)]
pub struct XstlTheme {
    pub bg_void: egui::Color32,       // fundo da janela
    pub bg_panel: egui::Color32,       // painéis
    pub bg_card: egui::Color32,        // cards
    pub bg_card_hover: egui::Color32,  // cards hover
    pub bg_input: egui::Color32,       // campos
    
    pub accent: egui::Color32,         // verde Xbox
    pub accent_dim: egui::Color32,
    pub accent_blue: egui::Color32,    // azul Microsoft
    
    pub text_hi: egui::Color32,
    pub text_mid: egui::Color32,
    pub text_low: egui::Color32,
    
    pub ok: egui::Color32,
    pub warn: egui::Color32,
    pub err: egui::Color32,
    
    pub radius: f32,
    pub radius_sm: f32,
    pub spacing: f32,
}

impl Default for XstlTheme {
    fn default() -> Self {
        Self {
            bg_void: egui::Color32::from_rgb(5, 7, 11),
            bg_panel: egui::Color32::from_rgb(13, 17, 24),
            bg_card: egui::Color32::from_rgb(22, 27, 36),
            bg_card_hover: egui::Color32::from_rgb(30, 37, 48),
            bg_input: egui::Color32::from_rgb(16, 21, 28),
            
            accent: egui::Color32::from_rgb(16, 200, 120),
            accent_dim: egui::Color32::from_rgb(16, 124, 16),
            accent_blue: egui::Color32::from_rgb(0, 120, 212),
            
            text_hi: egui::Color32::from_rgb(240, 243, 248),
            text_mid: egui::Color32::from_rgb(155, 163, 178),
            text_low: egui::Color32::from_rgb(100, 108, 122),
            
            ok: egui::Color32::from_rgb(48, 209, 88),
            warn: egui::Color32::from_rgb(255, 206, 32),
            err: egui::Color32::from_rgb(255, 69, 58),
            
            radius: 16.0,
            radius_sm: 8.0,
            spacing: 12.0,
        }
    }
}

impl XstlTheme {
    pub fn apply(&self, style: &mut egui::Style) {
        style.visuals.dark_mode = true;
        style.visuals.panel_fill = self.bg_void;
        style.visuals.window_fill = self.bg_void;
        style.visuals.faint_bg_color = self.bg_card;
        style.visuals.extreme_bg_color = self.bg_void;
        
        // Widgets
        let w = &mut style.visuals.widgets;
        w.noninteractive.bg_fill = self.bg_card;
        w.noninteractive.weak_bg_fill = self.bg_card;
        w.noninteractive.bg_stroke.color = egui::Color32::from_rgb(40, 48, 60);
        w.inactive.bg_fill = self.bg_input;
        w.inactive.weak_bg_fill = self.bg_input;
        w.hovered.bg_fill = self.bg_card_hover;
        w.hovered.weak_bg_fill = self.bg_card_hover;
        w.active.bg_fill = self.accent_dim;
        w.active.weak_bg_fill = self.accent_dim;
        
        w.noninteractive.fg_stroke.color = self.text_hi;
        w.inactive.fg_stroke.color = self.text_hi;
        w.hovered.fg_stroke.color = self.text_hi;
        w.active.fg_stroke.color = egui::Color32::WHITE;
        
        style.visuals.selection.bg_fill = self.accent_dim;
        style.visuals.selection.stroke.color = self.accent;
        
        // Arredondamento padrão
        let r = egui::Rounding::same(self.radius_sm);
        w.noninteractive.rounding = r;
        w.inactive.rounding = r;
        w.hovered.rounding = r;
        w.active.rounding = r;
        
        // Window
        style.visuals.window_rounding = egui::Rounding::same(self.radius);
        style.visuals.window_stroke.color = egui::Color32::from_rgb(40, 48, 60);
        style.visuals.window_shadow.color = egui::Color32::from_black_alpha(120);
    }

    /// Card com fundo sólido e borda sutil
    pub fn card_frame(&self, fill: egui::Color32) -> egui::Frame {
        egui::Frame::none()
            .fill(fill)
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgb(38, 45, 58)))
            .inner_margin(egui::Margin::symmetric(20.0, 16.0))
            .rounding(egui::Rounding::same(self.radius))
    }

    /// Botão pill
    pub fn pill(&self, text: impl Into<String>, selected: bool, fill: Option<egui::Color32>) -> egui::Button<'_> {
        let t: String = text.into();
        let color = if selected { egui::Color32::WHITE } else { self.text_mid };
        let bg = fill.unwrap_or_else(|| {
            if selected { self.accent_dim } else { self.bg_input }
        });
        egui::Button::new(egui::RichText::new(t).color(color).size(14.0))
            .fill(bg)
            .rounding(egui::Rounding::same(20.0))
            .min_size(egui::vec2(90.0, 32.0))
    }

    /// Botão primário (verde)
    pub fn button_primary(&self, text: impl Into<String>) -> egui::Button<'_> {
        let t: String = text.into();
        egui::Button::new(egui::RichText::new(t).color(egui::Color32::WHITE).size(15.0))
            .fill(self.accent_dim)
            .rounding(egui::Rounding::same(20.0))
            .min_size(egui::vec2(140.0, 40.0))
    }
}