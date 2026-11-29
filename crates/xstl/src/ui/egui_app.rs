//! XSTL Modern UI — Inspirado na OS do Xbox, toque moderno
//!
//! Curvas XL, gradientes, glassmorphism, glow, transparência.
//! Layout estilo tiles do Xbox Game Pass.

use crate::ui::theme::XstlTheme;
use crate::ui::xbox_mode::XboxModeInfo;
use crate::ui::game_selector::GameDetector;
use eframe::egui;

#[derive(Debug, Clone, PartialEq)]
pub enum UiState {
    Home,
    Games,
    Profiles,
    Settings,
    Graphics,
    Performance,
    About,
}

pub struct EguiXstlApp {
    pub state: UiState,
    pub theme: XstlTheme,
    pub games: Vec<crate::ui::game_selector::DetectedGame>,
    pub xbox_mode_info: Option<XboxModeInfo>,
    pub xbox_mode_cached: bool,
    // Graphics config
    pub resolution_idx: usize,
    pub ray_tracing: bool,
    pub upscaling_idx: usize,
    pub frame_gen: bool,
    pub antilag_idx: usize,
    // Status
    pub status_text: Option<(String, egui::Color32)>,
}

impl EguiXstlApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let theme = XstlTheme::default();
        let mut style = (*cc.egui_ctx.style()).clone();
        theme.apply(&mut style);
        cc.egui_ctx.set_style(style);

        Self {
            theme,
            state: UiState::Home,
            games: Vec::new(),
            xbox_mode_info: None,
            xbox_mode_cached: false,
            resolution_idx: 1,
            ray_tracing: false,
            upscaling_idx: 2,
            frame_gen: false,
            antilag_idx: 0,
            status_text: None,
        }
    }

    fn accent_gradient(&self, _rect: egui::Rect) -> egui::Color32 {
        let (a, b) = self.theme.accent_colors();
        // Gradiente simples: mistura média de verde Xbox e azul Microsoft
        egui::Color32::from_rgb(
            (a.r() as u16 / 2 + b.r() as u16 / 2) as u8,
            (a.g() as u16 / 2 + b.g() as u16 / 2) as u8,
            (a.b() as u16 / 2 + b.b() as u16 / 2) as u8,
        )
    }

    fn nav_button(&mut self, ui: &mut egui::Ui, label: &str, target: UiState) {
        let selected = self.state == target;
        let text = egui::RichText::new(label)
            .size(self.theme.font_size_lg)
            .color(if selected {
                egui::Color32::WHITE
            } else {
                egui::Color32::from_rgba_premultiplied(155, 163, 178, 255)
            });
        let button = egui::Button::new(text)
            .fill(if selected {
                egui::Color32::from_rgba_premultiplied(16, 200, 120, 25)
            } else {
                egui::Color32::TRANSPARENT
            })
            .rounding(egui::Rounding::same(self.theme.radius_sm))
            .min_size(egui::vec2(ui.available_width(), 40.0));
        if ui.add(button).clicked() {
            self.state = target;
        }
    }

    fn game_tile(&mut self, ui: &mut egui::Ui, game: &crate::ui::game_selector::DetectedGame) {
        let card_rounding = egui::Rounding::same(self.theme.radius_card);
        let card_fill = egui::Color32::from_rgba_premultiplied(255, 255, 255, 10);

        egui::Frame::none()
            .fill(card_fill)
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(255, 255, 255, 22)))
            .inner_margin(egui::Margin::symmetric(self.theme.spacing_lg, self.theme.spacing_lg))
            .rounding(card_rounding)
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - self.theme.spacing_2xl);

                // Título + status pill
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&game.display_name).size(self.theme.font_size_xl).color(egui::Color32::from_rgb(240, 243, 248)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (status, color) = match game.status {
                            crate::ui::game_selector::GameStatus::Ready => ("Pronto", self.theme.success),
                            crate::ui::game_selector::GameStatus::NeedsConfig => ("Configurar", self.theme.warning),
                            _ => ("Indisponível", self.theme.error),
                        };
                        let color = egui::Color32::from_rgb(color[0], color[1], color[2]);
                        egui::Frame::none()
                            .fill(egui::Color32::from_rgba_premultiplied(color.r(), color.g(), color.b(), 40))
                            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(color.r(), color.g(), color.b(), 120)))
                            .rounding(egui::Rounding::same(self.theme.radius_pill))
                            .inner_margin(egui::Margin::symmetric(14.0, 3.0))
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new(status).size(self.theme.font_size_xs).color(color));
                            });
                    });
                });

                ui.add_space(self.theme.spacing_sm);
                ui.label(
                    egui::RichText::new(game.path.display().to_string())
                        .size(self.theme.font_size_xs)
                        .color(egui::Color32::from_rgb(100, 108, 122)),
                );

                ui.add_space(self.theme.spacing_md);

                // Botões pill com gradiente
                ui.horizontal(|ui| {
                    let (_g1, _g2) = self.theme.accent_colors();
                    let accent = self.accent_gradient(ui.max_rect());
                    let play = egui::Button::new(
                        egui::RichText::new("▶  Jogar")
                            .size(self.theme.font_size_md)
                            .color(egui::Color32::WHITE),
                    )
                    .fill(accent)
                    .rounding(egui::Rounding::same(self.theme.radius_pill))
                    .min_size(egui::vec2(120.0, 36.0));
                    if ui.add(play).clicked() {
                        self.launch_game(&game.path.clone());
                    }

                    ui.add_space(self.theme.spacing_sm);

                    let configure = egui::Button::new(
                        egui::RichText::new("Configurar")
                            .size(self.theme.font_size_md)
                            .color(egui::Color32::from_rgb(200, 205, 215)),
                    )
                    .fill(egui::Color32::from_rgba_premultiplied(255, 255, 255, 14))
                    .rounding(egui::Rounding::same(self.theme.radius_pill))
                    .min_size(egui::vec2(120.0, 36.0));
                    if ui.add(configure).clicked() {
                        self.status_text = Some(("Configurações de jogo ainda não implementadas".into(), egui::Color32::YELLOW));
                    }
                });
            });

        ui.add_space(self.theme.spacing_md);
    }

    fn launch_game(&mut self, game_path: &std::path::PathBuf) {
        let xstl_exe = std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "xstl.exe".to_string());
        let game_path_str = game_path.display().to_string();

        let result = std::process::Command::new("cmd")
            .args(&["/c", "start", "", &xstl_exe, "run", &game_path_str])
            .spawn();

        match result {
            Ok(_) => self.status_text = Some(("Jogo iniciando...".into(), egui::Color32::GREEN)),
            Err(e) => {
                let _ = std::process::Command::new(&xstl_exe)
                    .arg("run")
                    .arg(&game_path_str)
                    .spawn();
                self.status_text = Some((format!("Erro ao iniciar via cmd: {}", e), egui::Color32::RED));
            }
        }
    }
}

impl eframe::App for EguiXstlApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.theme.draw_background(ctx);

        // Barra superior clean
        egui::TopBottomPanel::top("topbar")
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(13, 17, 24))
                    .inner_margin(egui::Margin::symmetric(24.0, 18.0)),
            )
            .show_separator_line(false)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("XSTL")
                            .size(self.theme.font_size_2xl)
                            .color(egui::Color32::WHITE)
                            .strong(),
                    );
                    ui.add_space(self.theme.spacing_xs);
                    ui.label(
                        egui::RichText::new("Xbox Series → PC")
                            .size(self.theme.font_size_sm)
                            .color(egui::Color32::from_rgb(155, 163, 178)),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if !self.xbox_mode_cached {
                            self.xbox_mode_info = Some(XboxModeInfo::detect());
                            self.xbox_mode_cached = true;
                        }
                        let xbox = self
                            .xbox_mode_info
                            .as_ref()
                            .map(|i| format!("Xbox Mode: {}", i.message))
                            .unwrap_or_else(|| "Xbox Mode: ...".into());
                        ui.label(egui::RichText::new(xbox).size(self.theme.font_size_xs).color(egui::Color32::from_rgb(100, 108, 122)));
                    });
                });
            });

        // Navegação lateral estilo tiles
        egui::SidePanel::left("sidebar")
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(13, 17, 24))
                    .inner_margin(egui::Margin::symmetric(16.0, 20.0)),
            )
            .min_width(220.0)
            .show_separator_line(false)
            .show(ctx, |ui| {
                ui.add_space(self.theme.spacing_sm);
                for (label, state) in [
                    ("Início", UiState::Home),
                    ("Jogos", UiState::Games),
                    ("Gráficos", UiState::Graphics),
                    ("Performance", UiState::Performance),
                    ("Perfis", UiState::Profiles),
                    ("Ajustes", UiState::Settings),
                    ("Sobre", UiState::About),
                ] {
                    ui.add_space(self.theme.spacing_xs);
                    self.nav_button(ui, label, state);
                }
            });

        // Conteúdo principal com cards
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(11, 14, 20))
                    .inner_margin(egui::Margin::symmetric(28.0, 24.0)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| match self.state {
                    UiState::Home => self.show_home(ui),
                    UiState::Games => self.show_games(ui),
                    UiState::Graphics => self.show_graphics(ui),
                    UiState::Performance => self.show_performance(ui),
                    UiState::Profiles => self.show_profiles(ui),
                    UiState::Settings => self.show_settings(ui),
                    UiState::About => self.show_about(ui),
                });
            });

        // Rodapé de status
        egui::TopBottomPanel::bottom("statusbar")
            .frame(
                egui::Frame::none()
                    .fill(egui::Color32::from_rgb(13, 17, 24))
                    .inner_margin(egui::Margin::symmetric(24.0, 8.0)),
            )
            .show_separator_line(false)
            .show(ctx, |ui| {
                if let Some((text, color)) = &self.status_text {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("●").color(*color));
                        ui.label(egui::RichText::new(text).size(self.theme.font_size_sm).color(egui::Color32::from_rgb(155, 163, 178)));
                    });
                }
            });

        ctx.request_repaint();
    }
}

impl EguiXstlApp {
    fn show_home(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new("Seus jogos, no hardware do seu PC")
                .size(self.theme.font_size_3xl)
                .color(egui::Color32::WHITE)
                .strong(),
        );
        ui.add_space(self.theme.spacing_xs);
        ui.label(
            egui::RichText::new("Jogos Xbox Series X|S rodando nativamente no seu PC.")
                .size(self.theme.font_size_lg)
                .color(egui::Color32::from_rgb(155, 163, 178)),
        );
        ui.add_space(self.theme.spacing_lg);

        // Card de ações rápidas com gradiente
        let accent = self.accent_gradient(ui.max_rect());
        egui::Frame::none()
            .fill(accent)
            .rounding(egui::Rounding::same(self.theme.radius_card))
            .inner_margin(egui::Margin::symmetric(self.theme.spacing_xl, self.theme.spacing_lg))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new("Começar agora")
                        .size(self.theme.font_size_2xl)
                        .color(egui::Color32::WHITE)
                        .strong(),
                );
                ui.add_space(self.theme.spacing_xs);
                ui.label(
                    egui::RichText::new("Execute um jogo da sua biblioteca Xbox Series no seu PC.")
                        .size(self.theme.font_size_md)
                        .color(egui::Color32::from_rgba_premultiplied(255, 255, 255, 200)),
                );
                ui.add_space(self.theme.spacing_md);
                let btn = egui::Button::new(
                    egui::RichText::new("Ver meus jogos  →")
                        .size(self.theme.font_size_lg)
                        .color(egui::Color32::WHITE),
                )
                .fill(egui::Color32::from_rgb(255, 255, 255))
                .rounding(egui::Rounding::same(self.theme.radius_pill))
                .min_size(egui::vec2(220.0, 48.0));
                if ui.add(btn).clicked() {
                    self.state = UiState::Games;
                }
            });

        ui.add_space(self.theme.spacing_xl);

        // Info rápida
        if self.games.is_empty() {
            self.games = GameDetector::new().scan();
        }
        if self.games.is_empty() {
            ui.label(
                egui::RichText::new("Nenhum jogo detectado. Coloque a pasta do jogo em um dos diretórios padrão.")
                    .size(self.theme.font_size_md)
                    .color(egui::Color32::from_rgb(255, 206, 32)),
            );
        } else {
            ui.label(
                egui::RichText::new(format!("{} jogo(s) detectado(s)", self.games.len()))
                    .size(self.theme.font_size_lg)
                    .color(egui::Color32::from_rgb(240, 243, 248)),
            );
        }
    }

    fn show_games(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new("Jogos")
                .size(self.theme.font_size_2xl)
                .color(egui::Color32::WHITE)
                .strong(),
        );
        ui.add_space(self.theme.spacing_md);

        ui.horizontal(|ui| {
            let rescan = egui::Button::new(
                egui::RichText::new("🔄 Procurar jogos")
                    .size(self.theme.font_size_sm)
                    .color(egui::Color32::from_rgb(200, 205, 215)),
            )
            .fill(egui::Color32::from_rgba_premultiplied(255, 255, 255, 12))
            .rounding(egui::Rounding::same(self.theme.radius_pill));
            if ui.add(rescan).clicked() {
                self.games = GameDetector::new().scan();
            }
        });

        ui.add_space(self.theme.spacing_md);

        if self.games.is_empty() {
            self.games = GameDetector::new().scan();
        }

        if self.games.is_empty() {
            ui.label(
                egui::RichText::new("Nenhum jogo encontrado.")
                    .size(self.theme.font_size_md)
                    .color(egui::Color32::from_rgb(155, 163, 178)),
            );
            return;
        }

        let games = self.games.clone();
        for game in &games {
            self.game_tile(ui, game);
        }
    }

    fn show_graphics(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new("Gráficos")
                .size(self.theme.font_size_2xl)
                .color(egui::Color32::WHITE)
                .strong(),
        );
        ui.add_space(self.theme.spacing_md);

        // Resolução
        egui::Frame::none()
            .fill(egui::Color32::from_rgba_premultiplied(255, 255, 255, 10))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(255, 255, 255, 18)))
            .rounding(egui::Rounding::same(self.theme.radius_card))
            .inner_margin(egui::Margin::symmetric(self.theme.spacing_xl, self.theme.spacing_lg))
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - self.theme.spacing_2xl);
                ui.label(egui::RichText::new("Resolução").size(self.theme.font_size_lg).color(egui::Color32::WHITE));
                ui.add_space(self.theme.spacing_sm);
                let res = ["1280×720", "1920×1080", "2560×1440", "3840×2160"];
                ui.horizontal_wrapped(|ui| {
                    for (i, r) in res.iter().enumerate() {
                        let sel = self.resolution_idx == i;
                        if ui.add(egui::Button::new(
                            egui::RichText::new(*r).color(if sel { egui::Color32::WHITE } else { egui::Color32::from_rgb(155, 163, 178) })
                        ).fill(if sel { egui::Color32::from_rgba_premultiplied(16, 200, 120, 40) } else { egui::Color32::from_rgba_premultiplied(255, 255, 255, 8) })
                         .rounding(egui::Rounding::same(self.theme.radius_pill))).clicked() {
                            self.resolution_idx = i;
                        }
                        ui.add_space(4.0);
                    }
                });
            });

        ui.add_space(self.theme.spacing_md);

        // Ray tracing
        egui::Frame::none()
            .fill(egui::Color32::from_rgba_premultiplied(255, 255, 255, 10))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(255, 255, 255, 18)))
            .rounding(egui::Rounding::same(self.theme.radius_card))
            .inner_margin(egui::Margin::symmetric(self.theme.spacing_xl, self.theme.spacing_lg))
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - self.theme.spacing_2xl);
                ui.checkbox(&mut self.ray_tracing, "Ray Tracing");
                ui.label(
                    egui::RichText::new("Requer GPU com suporte a DXR. Recomendado para 8 GB+ VRAM.")
                        .size(self.theme.font_size_xs)
                        .color(egui::Color32::from_rgb(100, 108, 122)),
                );
            });

        ui.add_space(self.theme.spacing_md);

        // Upscaling
        egui::Frame::none()
            .fill(egui::Color32::from_rgba_premultiplied(255, 255, 255, 10))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(255, 255, 255, 18)))
            .rounding(egui::Rounding::same(self.theme.radius_card))
            .inner_margin(egui::Margin::symmetric(self.theme.spacing_xl, self.theme.spacing_lg))
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - self.theme.spacing_2xl);
                ui.label(egui::RichText::new("Upscaling").size(self.theme.font_size_lg).color(egui::Color32::WHITE));
                ui.add_space(self.theme.spacing_sm);
                let techs = ["FSR 4", "FSR 3.1", "DLSS", "XeSS", "Desligado"];
                for (i, t) in techs.iter().enumerate() {
                    let sel = self.upscaling_idx == i;
                    ui.horizontal(|ui| {
                        if ui.add(egui::Button::new(
                            egui::RichText::new(*t).color(if sel { egui::Color32::WHITE } else { egui::Color32::from_rgb(155, 163, 178) })
                        ).fill(if sel { egui::Color32::from_rgba_premultiplied(16, 200, 120, 40) } else { egui::Color32::from_rgba_premultiplied(255, 255, 255, 6) })
                         .rounding(egui::Rounding::same(self.theme.radius_pill)).min_size(egui::vec2(160.0, 34.0))).clicked() {
                            self.upscaling_idx = i;
                        }
                    });
                }
            });

        ui.add_space(self.theme.spacing_md);

        // Frame Generation
        egui::Frame::none()
            .fill(egui::Color32::from_rgba_premultiplied(255, 255, 255, 10))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(255, 255, 255, 18)))
            .rounding(egui::Rounding::same(self.theme.radius_card))
            .inner_margin(egui::Margin::symmetric(self.theme.spacing_xl, self.theme.spacing_lg))
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - self.theme.spacing_2xl);
                ui.checkbox(&mut self.frame_gen, "Frame Generation (MFG)");
                ui.label(
                    egui::RichText::new("Gera quadros extras via FSR/DLSS/XeSS. Requer tecnologia de upscaling ativa.")
                        .size(self.theme.font_size_xs)
                        .color(egui::Color32::from_rgb(100, 108, 122)),
                );
            });

        ui.add_space(self.theme.spacing_xl);

        // Nota honesta
        egui::Frame::none()
            .fill(egui::Color32::from_rgba_premultiplied(255, 206, 32, 16))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(255, 206, 32, 80)))
            .rounding(egui::Rounding::same(self.theme.radius_sm))
            .inner_margin(egui::Margin::symmetric(self.theme.spacing_md, self.theme.spacing_sm))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("Nota: estas configurações ainda não são injetadas no jogo automaticamente.")
                        .size(self.theme.font_size_xs)
                        .color(egui::Color32::from_rgb(255, 206, 32)),
                );
            });
    }

    fn show_performance(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new("Performance")
                .size(self.theme.font_size_2xl)
                .color(egui::Color32::WHITE)
                .strong(),
        );
        ui.add_space(self.theme.spacing_md);

        let cards = [
            ("Threads de compilação", "XSTL_COMPILE_THREADS (default 4)"),
            ("Uso máximo de RAM", "XSTL_MAX_RAM_PERCENT (default 75%)"),
            ("Workers de pipeline", "XSTL_PREPARE_WORKERS (hard cap 2)"),
            ("Tamanho do batch", "XSTL_BATCH_SIZE (default 50)"),
        ];
        for (title, cmd) in cards {
            egui::Frame::none()
                .fill(egui::Color32::from_rgba_premultiplied(255, 255, 255, 8))
                .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(255, 255, 255, 15)))
                .rounding(egui::Rounding::same(self.theme.radius_card))
                .inner_margin(egui::Margin::symmetric(self.theme.spacing_xl, self.theme.spacing_md))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width() - self.theme.spacing_2xl);
                    ui.label(egui::RichText::new(title).size(self.theme.font_size_lg).color(egui::Color32::WHITE));
                    ui.label(
                        egui::RichText::new(cmd)
                            .size(self.theme.font_size_xs)
                            .color(egui::Color32::from_rgb(100, 108, 122))
                            .family(egui::FontFamily::Monospace),
                    );
                });
            ui.add_space(self.theme.spacing_sm);
        }

        ui.add_space(self.theme.spacing_md);
        egui::Frame::none()
            .fill(egui::Color32::from_rgba_premultiplied(0, 120, 212, 14))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(0, 120, 212, 70)))
            .rounding(egui::Rounding::same(self.theme.radius_sm))
            .inner_margin(egui::Margin::symmetric(self.theme.spacing_md, self.theme.spacing_sm))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new("A configure também via xstl.toml: [performance]")
                        .size(self.theme.font_size_xs)
                        .color(egui::Color32::from_rgb(140, 190, 240)),
                );
            });
    }

    fn show_profiles(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new("Perfis")
                .size(self.theme.font_size_2xl)
                .color(egui::Color32::WHITE)
                .strong(),
        );
        ui.add_space(self.theme.spacing_md);
        ui.label(
            egui::RichText::new("Perfis são salvos localmente por título em %LOCALAPPDATA%\\xstl\\<title>\\.")
                .size(self.theme.font_size_sm)
                .color(egui::Color32::from_rgb(155, 163, 178)),
        );
        ui.add_space(self.theme.spacing_md);

        ui.label(
            egui::RichText::new("Em breve: gerenciamento completo de perfis de usuário.")
                .size(self.theme.font_size_md)
                .color(egui::Color32::from_rgb(255, 206, 32)),
        );
    }

    fn show_settings(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new("Ajustes")
                .size(self.theme.font_size_2xl)
                .color(egui::Color32::WHITE)
                .strong(),
        );
        ui.add_space(self.theme.spacing_md);

        let info = XboxModeInfo::detect();
        egui::Frame::none()
            .fill(egui::Color32::from_rgba_premultiplied(16, 200, 120, 10))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(16, 200, 120, 50)))
            .rounding(egui::Rounding::same(self.theme.radius_card))
            .inner_margin(egui::Margin::symmetric(self.theme.spacing_xl, self.theme.spacing_lg))
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - self.theme.spacing_2xl);
                ui.label(egui::RichText::new("Xbox Mode (Full Screen Experience)").size(self.theme.font_size_lg).color(egui::Color32::WHITE));
                ui.add_space(self.theme.spacing_sm);
                ui.label(
                    egui::RichText::new(&info.message)
                        .size(self.theme.font_size_md)
                        .color(egui::Color32::from_rgb(155, 163, 178)),
                );
                ui.add_space(self.theme.spacing_md);

                let xbox = self
                    .xbox_mode_info
                    .as_ref()
                    .map(|i| i.message.clone())
                    .unwrap_or_else(|| info.message.clone());


                let btn = egui::Button::new(
                    egui::RichText::new("🟢 Ativar Xbox Mode (Win+F11)")
                        .size(self.theme.font_size_md)
                        .color(egui::Color32::WHITE),
                )
                .fill(egui::Color32::from_rgb(16, 124, 16))
                .rounding(egui::Rounding::same(self.theme.radius_pill))
                .min_size(egui::vec2(260.0, 40.0));
                if ui.add(btn).clicked() {
                    let _ = info.activate();
                    self.status_text = Some((xbox, egui::Color32::GREEN));
                }
            });
    }

    fn show_about(&mut self, ui: &mut egui::Ui) {
        ui.label(
            egui::RichText::new("XSTL")
                .size(self.theme.font_size_2xl)
                .color(egui::Color32::WHITE)
                .strong(),
        );
        ui.add_space(self.theme.spacing_xs);
        ui.label(
            egui::RichText::new("Xbox Series Translation Layer — v0.1.0")
                .size(self.theme.font_size_md)
                .color(egui::Color32::from_rgb(155, 163, 178)),
        );
        ui.add_space(self.theme.spacing_md);
        ui.label(
            egui::RichText::new("Camada de compatibilidade Xbox Series X|S → Windows, sem emulação de CPU.")
                .size(self.theme.font_size_sm)
                .color(egui::Color32::from_rgb(155, 163, 178)),
        );
        ui.add_space(self.theme.spacing_lg);

        egui::Frame::none()
            .fill(egui::Color32::from_rgba_premultiplied(255, 255, 255, 8))
            .stroke(egui::Stroke::new(1.0, egui::Color32::from_rgba_premultiplied(255, 255, 255, 15)))
            .rounding(egui::Rounding::same(self.theme.radius_card))
            .inner_margin(egui::Margin::symmetric(self.theme.spacing_xl, self.theme.spacing_md))
            .show(ui, |ui| {
                ui.set_width(ui.available_width() - self.theme.spacing_2xl);
                ui.label(
                    egui::RichText::new("Baseado no XCL (GPL-3.0). Com aviso de erros e stubs para recursos em construção.")
                        .size(self.theme.font_size_sm)
                        .color(egui::Color32::from_rgb(100, 108, 122)),
                );
            });

        ui.add_space(self.theme.spacing_lg);
        ui.label(
            egui::RichText::new("XSTL não contém arquivos, código, ativos ou chaves de jogos nem da Microsoft.")
                .size(self.theme.font_size_xs)
                .color(egui::Color32::from_rgb(100, 108, 122)),
        );
    }
}

pub fn run_ui() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 820.0])
            .with_title("XSTL — Xbox Series Translation Layer"),
        ..Default::default()
    };

    eframe::run_native(
        "XSTL",
        options,
        Box::new(|cc| Ok(Box::new(EguiXstlApp::new(cc)))),
    )
}

fn dirs_home() -> std::path::PathBuf {
    std::env::var("USERPROFILE")
        .ok()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("C:\\"))
}