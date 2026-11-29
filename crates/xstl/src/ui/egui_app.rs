//! XSTL UI — redesenhada, funcional, cores sólidas
//!
//! Telas: Início, Jogos, Gráficos, Performance, Sobre.
//! Configurações são salvas em xstl.toml e aplicadas no launch.

use crate::ui::theme::XstlTheme;
use crate::ui::game_selector::GameDetector;
use eframe::egui;

#[derive(Debug, Clone, PartialEq)]
pub enum Page {
    Home,
    Games,
    Graphics,
    Performance,
    About,
}

pub struct EguiXstlApp {
    pub page: Page,
    pub theme: XstlTheme,

    // Jogos
    pub games: Vec<crate::ui::game_selector::DetectedGame>,
    pub scanning: bool,

    // Config gráfica (aplicada no launch via env + xstl.toml)
    pub resolution_w: u32,
    pub resolution_h: u32,
    pub ray_tracing: bool,
    pub upscaling: usize, // 0=Auto,1=FSR4,2=FSR3,3=DLSS,4=XeSS,5=Off
    pub frame_gen: bool,
    pub antilag: usize,   // 0=Off,1=AntiLag2,2=Reflex,3=ReflexBoost
    pub compile_threads: u32,
    pub max_ram: u32,
    pub workers: u32,
    pub kb_mouse: bool,

    // GPU info (real)
    pub gpu_name: String,
    pub gpu_vendor: String,
    pub gpu_vram_mb: u32,
    pub gpu_detected: bool,
    pub cpu_info: Option<crate::cpu_detect::CpuInfo>,
    pub cpu_detected: bool,

    // Status
    pub toast: Option<(String, egui::Color32)>,
}

impl EguiXstlApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let theme = XstlTheme::default();
        let mut style = (*cc.egui_ctx.style()).clone();
        theme.apply(&mut style);
        cc.egui_ctx.set_style(style);

        Self {
            theme,
            page: Page::Home,
            games: Vec::new(),
            scanning: false,
            resolution_w: 1920,
            resolution_h: 1080,
            ray_tracing: false,
            upscaling: 0,
            frame_gen: false,
            antilag: 0,
            compile_threads: 2,
            max_ram: 75,
            workers: 2,
            kb_mouse: true,
            gpu_name: "detectando…".to_string(),
            gpu_vendor: String::new(),
            gpu_vram_mb: 0,
            gpu_detected: false,
            cpu_info: None,
            cpu_detected: false,
            toast: None,
        }
    }

    fn toast_ok(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), self.theme.ok));
    }
    fn toast_warn(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), self.theme.warn));
    }
    fn toast_err(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), self.theme.err));
    }

    /// Salva a configuração atual no xstl.toml do título
    fn save_config(&mut self, game_path: &std::path::Path) {
        let title_dir = game_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "Unknown".to_string());
        let data_root = std::env::var("XSTL_DATA_ROOT")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| {
                dirs_home()
                    .join("AppData")
                    .join("Local")
                    .join("xstl")
                    .join(&title_dir)
            });
        let cfg_path = data_root.join("xstl.toml");
        let _ = std::fs::create_dir_all(&data_root);

        let upscaling_name = ["auto", "fsr31", "fsr22", "dlss", "xess", "off"][self.upscaling];
        let antilag_name = ["off", "antilag2", "reflex", "reflexboost"][self.antilag];

        let content = format!(
            r#"# Gerado pelo XSTL
device_type = "anaconda"
gamertag = "Player"
sandbox_id = "RETAIL"
title_memory = "auto"
graphics = "d3d12"
raytracing = "{rt}"
window_width = {w}
window_height = {h}
keyboard_mouse = {kbm}

[performance]
compile_threads = {ct}
max_ram_percent = {mr}
batch_size = 50
batch_delay_ms = 500
psa_cache = true

[upscaling]
technology = "{up}"
frame_generation = {fg}

[antilag]
mode = "{al}"
"#,
            rt = if self.ray_tracing { "on" } else { "off" },
            w = self.resolution_w,
            h = self.resolution_h,
            kbm = self.kb_mouse,
            ct = self.compile_threads,
            mr = self.max_ram,
            up = upscaling_name,
            fg = self.frame_gen,
            al = antilag_name,
        );

        match std::fs::write(&cfg_path, content) {
            Ok(_) => self.toast_ok(format!("Config salva: {}", cfg_path.display())),
            Err(e) => self.toast_err(format!("Erro ao salvar: {}", e)),
        }
    }

    fn launch_game(&mut self, game_path: &std::path::PathBuf) {
        // 1. Salva config no xstl.toml
        self.save_config(game_path);

        // 2. Monta env vars de upscaling/antilag
        let upscaling_name = ["auto", "fsr4", "fsr31", "dlss", "xess", "off"][self.upscaling];
        let antilag_name = ["", "antilag2", "reflex", "reflexboost"][self.antilag];
        let xstl_exe = std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "xstl.exe".to_string());

        // 3. Spawn via cmd /c start (janela visível)
        let result = std::process::Command::new("cmd")
            .args(&["/c", "start", "", &xstl_exe, "run", &game_path.display().to_string()])
            .env("XSTL_COMPILE_THREADS", self.compile_threads.to_string())
            .env("XSTL_MAX_RAM_PERCENT", self.max_ram.to_string())
            .env("XSTL_PREPARE_WORKERS", self.workers.to_string())
            .env("XSTL_UPSCALING", upscaling_name)
            .env("XSTL_FRAME_GEN", if self.frame_gen { "1" } else { "0" })
            .env("XSTL_RAYTRACING", if self.ray_tracing { "on" } else { "off" })
            .env("XSTL_KEYBOARD_MOUSE", if self.kb_mouse { "1" } else { "0" })
            .spawn();

        match result {
            Ok(_) => {
                let extra = if antilag_name.is_empty() {
                    String::new()
                } else {
                    format!(" + {}", antilag_name)
                };
                self.toast_ok(format!("Iniciando{}…", extra));
            }
            Err(e) => {
                let _ = std::process::Command::new(&xstl_exe)
                    .arg("run")
                    .arg(game_path.display().to_string())
                    .spawn();
                self.toast_err(format!("Erro ao iniciar: {}", e));
            }
        }
    }

    fn detect_gpu(&mut self) {
        // Detecta GPU via PowerShell (CIM) — uma vez só
        if self.gpu_detected {
            return;
        }
        if let Ok(out) = std::process::Command::new("powershell")
            .args(&["-NoProfile", "-Command",
                "Get-CimInstance Win32_VideoController | Select-Object -First 1 Name,AdapterRAM,VideoProcessor | ConvertTo-Json -Compress"])
            .output()
        {
            let json = String::from_utf8_lossy(&out.stdout);
            // parse simples sem serde_json
            if let Some(n) = extract_json_str(&json, "Name") {
                self.gpu_name = n;
            }
            if let Some(r) = extract_json_u64(&json, "AdapterRAM") {
                self.gpu_vram_mb = (r / (1024 * 1024)) as u32;
            }
            let lname = self.gpu_name.to_lowercase();
            self.gpu_vendor = if lname.contains("nvidia") || lname.contains("geforce") {
                "NVIDIA"
            } else if lname.contains("amd") || lname.contains("radeon") {
                "AMD"
            } else if lname.contains("intel") {
                "Intel"
            } else {
                "Desconhecido"
            }.to_string();
            self.gpu_detected = true;
        }
    }
}

fn extract_json_str(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\":\"", key);
    let start = json.find(&pat)? + pat.len();
    let end = json[start..].find('"')? + start;
    Some(json[start..end].to_string())
}

fn extract_json_u64(json: &str, key: &str) -> Option<u64> {
    let pat = format!("\"{}\":", key);
    let start = json.find(&pat)? + pat.len();
    let rest = &json[start..];
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

fn dirs_home() -> std::path::PathBuf {
    std::env::var("USERPROFILE")
        .ok()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("C:\\"))
}

impl eframe::App for EguiXstlApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.detect_gpu();
        self.detect_cpu();
        let t = self.theme.clone();

        // ===== Barra superior =====
        egui::TopBottomPanel::top("top")
            .frame(egui::Frame::none()
                .fill(t.bg_panel)
                .inner_margin(egui::Margin::symmetric(22.0, 14.0)))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("XSTL").strong().size(22.0).color(t.accent));
                    ui.add_space(4.0);
                    ui.label(egui::RichText::new("Xbox Series → PC").size(13.0).color(t.text_low));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.gpu_detected {
                            ui.label(egui::RichText::new(format!(
                                "{} · {} MB", self.gpu_name, self.gpu_vram_mb))
                                .size(12.0).color(t.text_low));
                        }
                    });
                });
            });

        // ===== Menu lateral =====
        egui::SidePanel::left("nav")
            .frame(egui::Frame::none()
                .fill(t.bg_panel)
                .inner_margin(egui::Margin::symmetric(14.0, 16.0)))
            .min_width(200.0)
            .show(ctx, |ui| {
                for (label, page) in [
                    ("Início", Page::Home),
                    ("Jogos", Page::Games),
                    ("Gráficos", Page::Graphics),
                    ("Performance", Page::Performance),
                    ("Sobre", Page::About),
                ] {
                    ui.add_space(4.0);
                    let sel = self.page == page;
                    if ui.add(t.pill(label, sel, None)).clicked() {
                        self.page = page;
                    }
                }
            });

        // ===== Conteúdo =====
        egui::CentralPanel::default()
            .frame(egui::Frame::none()
                .fill(t.bg_void)
                .inner_margin(egui::Margin::symmetric(24.0, 20.0)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    match self.page {
                        Page::Home => self.page_home(ui),
                        Page::Games => self.page_games(ui),
                        Page::Graphics => self.page_graphics(ui),
                        Page::Performance => self.page_performance(ui),
                        Page::About => self.page_about(ui),
                    }
                });
            });

        // ===== Toast =====
        if let Some((msg, color)) = self.toast.clone() {
            egui::TopBottomPanel::bottom("toast")
                .frame(egui::Frame::none().fill(t.bg_panel).inner_margin(egui::Margin::symmetric(22.0, 8.0)))
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("●").color(color));
                        ui.label(egui::RichText::new(msg).size(13.0).color(t.text_mid));
                    });
                });
        }

        ctx.request_repaint();
    }
}

impl EguiXstlApp {
    fn detect_cpu(&mut self) {
        if self.cpu_detected { return; }
        self.cpu_info = Some(crate::cpu_detect::CpuInfo::detect());
        self.cpu_detected = true;
    }

    fn page_home(&mut self, ui: &mut egui::Ui) {
        let t = self.theme.clone();
        ui.label(egui::RichText::new("Bem-vindo ao XSTL").strong().size(30.0).color(t.text_hi));
        ui.add_space(2.0);
        ui.label(egui::RichText::new("Jogos Xbox Series X|S rodando nativamente no seu PC.").size(15.0).color(t.text_mid));
        ui.add_space(14.0);

        // Card GPU
        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            ui.label(egui::RichText::new("Seu sistema").strong().size(16.0).color(t.text_hi));
            ui.add_space(6.0);
            if let Some(cpu) = &self.cpu_info {
                ui.label(egui::RichText::new(format!("CPU: {}", cpu.name)).size(14.0).color(t.text_mid));
                ui.label(egui::RichText::new(format!("     {} cores / {} threads, {} MHz", cpu.cores, cpu.threads, cpu.max_clock_mhz)).size(12.0).color(t.text_low));
            } else {
                ui.label(egui::RichText::new("CPU: detectando...").size(14.0).color(t.text_mid));
            }
            ui.add_space(4.0);
            ui.label(egui::RichText::new(format!("GPU: {} ({} MB VRAM)", self.gpu_name, self.gpu_vram_mb)).size(14.0).color(t.text_mid));
            ui.add_space(4.0);
            let vendor_color = match self.gpu_vendor.as_str() {
                "NVIDIA" => t.ok,
                "AMD" => t.warn,
                "Intel" => t.accent_blue,
                _ => t.text_low,
            };
            ui.label(egui::RichText::new(format!("Vendor: {}", self.gpu_vendor)).size(12.0).color(vendor_color));
            ui.add_space(4.0);
            let note = match self.gpu_vendor.as_str() {
                "NVIDIA" => "DLSS disponivel. FSR tambem funciona.",
                "AMD" => "FSR recomendado. Anti-Lag 2 se RDNA2+.",
                "Intel" => "XeSS disponivel.",
                _ => "FSR recomendado.",
            };
            ui.label(egui::RichText::new(note).size(12.0).color(t.text_low));
        });
        ui.add_space(14.0);

        // CTA
        if ui.add(t.button_primary("Ver meus jogos")).clicked() {
            self.page = Page::Games;
        }

        if ui.add(t.button_primary("Ver meus jogos  →")).clicked() {
            self.page = Page::Games;
        }
    }

    fn page_games(&mut self, ui: &mut egui::Ui) {
        let t = self.theme.clone();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Jogos").strong().size(26.0).color(t.text_hi));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(t.pill("Procurar", false, None)).clicked() {
                    self.games = GameDetector::new().scan();
                    if self.games.is_empty() {
                        self.toast_warn("Nenhum jogo detectado");
                    } else {
                        self.toast_ok(format!("{} jogo(s) encontrado(s)", self.games.len()));
                    }
                }
            });
        });
        ui.add_space(10.0);

        if self.games.is_empty() {
            ui.label(egui::RichText::new("Nenhum jogo detectado. Clique em Procurar ou coloque o jogo em uma pasta conhecida.")
                .size(14.0).color(t.text_mid));
            return;
        }

        let games = self.games.clone();
        for game in &games {
            t.card_frame(t.bg_card).show(ui, |ui| {
                ui.set_width(ui.available_width() - 40.0);
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(&game.display_name).strong().size(17.0).color(t.text_hi));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (s, c) = match game.status {
                            crate::ui::game_selector::GameStatus::Ready => ("Pronto", t.ok),
                            crate::ui::game_selector::GameStatus::NeedsConfig => ("Configurar", t.warn),
                            _ => ("Indisponível", t.err),
                        };
                        ui.label(egui::RichText::new(s).color(c).size(12.0));
                    });
                });
                ui.add_space(4.0);
                ui.label(egui::RichText::new(game.path.display().to_string()).size(11.0).color(t.text_low));
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    let g = game.path.clone();
                    if ui.add(t.button_primary("▶  Jogar")).clicked() {
                        self.launch_game(&g);
                    }
                });
            });
            ui.add_space(10.0);
        }
    }

    fn page_graphics(&mut self, ui: &mut egui::Ui) {
        let t = self.theme.clone();
        ui.label(egui::RichText::new("Gráficos").strong().size(26.0).color(t.text_hi));
        ui.add_space(10.0);

        // Resolução
        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            ui.label(egui::RichText::new("Resolução").strong().size(15.0).color(t.text_hi));
            ui.add_space(8.0);
            let res = [(1280u32, 720u32), (1920, 1080), (2560, 1440), (3840, 2160)];
            let labels = ["1280×720", "1920×1080", "2560×1440", "3840×2160"];
            ui.horizontal_wrapped(|ui| {
                for (i, l) in labels.iter().enumerate() {
                    let sel = self.resolution_w == res[i].0 && self.resolution_h == res[i].1;
                    if ui.add(t.pill(*l, sel, None)).clicked() {
                        self.resolution_w = res[i].0;
                        self.resolution_h = res[i].1;
                    }
                }
            });
        });
        ui.add_space(10.0);

        // Ray tracing (com bloqueio por VRAM)
        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            let rt_ok = self.gpu_vram_mb >= 8192 || self.gpu_vram_mb == 0;
            ui.horizontal(|ui| {
                let mut chk = self.ray_tracing;
                let resp = ui.checkbox(&mut chk, "Ray Tracing");
                if resp.changed() { self.ray_tracing = chk; }
                if !rt_ok {
                    self.ray_tracing = false;
                    ui.label(egui::RichText::new("🔒 requer 8 GB+ VRAM").size(12.0).color(t.warn));
                }
            });
            ui.label(egui::RichText::new("Requer GPU com DXR. Bloqueado abaixo de 8 GB de VRAM.").size(12.0).color(t.text_low));
        });
        ui.add_space(10.0);

        // Upscaling — mutuamente exclusivo com frame gen
        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            ui.label(egui::RichText::new("Upscaling").strong().size(15.0).color(t.text_hi));
            ui.add_space(6.0);
            let techs = ["Auto", "FSR 4", "FSR 3.1", "DLSS", "XeSS", "Desligado"];
            ui.horizontal_wrapped(|ui| {
                for (i, label) in techs.iter().enumerate() {
                    if ui.add(t.pill(*label, self.upscaling == i, None)).clicked() {
                        self.upscaling = i;
                        if i == 5 {
                            self.frame_gen = false; // FG exige upscaling
                            self.toast_warn("Frame Generation desligado (exige upscaling)");
                        }
                    }
                }
            });
            ui.add_space(6.0);
            // Lock icons para techs incompatíveis com a GPU
            ui.horizontal_wrapped(|ui| {
                if self.gpu_vendor == "AMD" {
                    ui.label(egui::RichText::new("🔒 DLSS indisponível em GPU AMD").size(11.0).color(t.warn));
                }
                if self.gpu_vendor == "Intel" {
                    ui.label(egui::RichText::new("🔒 DLSS indisponível em GPU Intel").size(11.0).color(t.warn));
                }
                if self.gpu_vendor != "Intel" && !self.gpu_vendor.is_empty() {
                    ui.label(egui::RichText::new("🔒 XeSS ideal em Intel Arc").size(11.0).color(t.text_low));
                }
            });
        });
        ui.add_space(10.0);

        // Frame Generation — bloqueado se upscaling off
        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            let up_on = self.upscaling != 5;
            ui.horizontal(|ui| {
                let mut fg = self.frame_gen && up_on;
                let resp = ui.checkbox(&mut fg, "Frame Generation (MFG)");
                if resp.changed() { self.frame_gen = fg; }
                if !up_on {
                    self.frame_gen = false;
                    ui.label(egui::RichText::new("🔒 exige upscaling ativo").size(12.0).color(t.warn));
                }
            });
            ui.label(egui::RichText::new("Gera quadros extras. Exige FSR/DLSS/XeSS ativo.").size(12.0).color(t.text_low));
        });
        ui.add_space(10.0);

        // Anti-Lag
        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            ui.label(egui::RichText::new("Redução de latência").strong().size(15.0).color(t.text_hi));
            ui.add_space(6.0);
            let modes = ["Desligado", "Anti-Lag 2 (AMD)", "Reflex", "Reflex Boost"];
            ui.horizontal_wrapped(|ui| {
                for (i, m) in modes.iter().enumerate() {
                    if ui.add(t.pill(*m, self.antilag == i, None)).clicked() {
                        self.antilag = i;
                        if i == 1 && self.gpu_vendor != "AMD" {
                            self.toast_warn("Anti-Lag 2 é para GPU AMD");
                        }
                        if i == 3 && self.gpu_vendor != "NVIDIA" {
                            self.toast_warn("Reflex Boost é para NVIDIA RTX");
                        }
                    }
                }
            });
        });
        ui.add_space(16.0);

        // Salvar
        if ui.add(t.button_primary("💾 Salvar configuração")).clicked() {
            // Salva para o primeiro jogo detectado
            if let Some(g) = self.games.first().cloned() {
                self.save_config(&g.path);
            } else {
                self.toast_warn("Nenhum jogo detectado para salvar config");
            }
        }
    }

    fn page_performance(&mut self, ui: &mut egui::Ui) {
        let t = self.theme.clone();
        ui.label(egui::RichText::new("Performance").strong().size(26.0).color(t.text_hi));
        ui.label(egui::RichText::new("Limites de RAM e CPU para a pré-compilação de shaders/pipelines.").size(13.0).color(t.text_mid));
        ui.add_space(12.0);

        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Threads de compilação:").size(14.0).color(t.text_hi));
                ui.add(egui::DragValue::new(&mut self.compile_threads).range(1..=8).speed(0.2));
            });
            ui.label(egui::RichText::new("Menos threads = menos RAM, mais lento. 4 processos xstl = ~1,5 GB cada.").size(11.0).color(t.text_low));
        });
        ui.add_space(10.0);

        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Uso máximo de RAM (%):").size(14.0).color(t.text_hi));
                ui.add(egui::Slider::new(&mut self.max_ram, 30..=95).show_value(true));
            });
            ui.label(egui::RichText::new("A compilação pausa quando a RAM passar deste limite.").size(11.0).color(t.text_low));
        });
        ui.add_space(10.0);

        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Workers de pipeline:").size(14.0).color(t.text_hi));
                ui.add(egui::DragValue::new(&mut self.workers).range(1..=4).speed(0.2));
            });
            ui.label(egui::RichText::new("Processos separados de build. Cada um usa ~1,5 GB de RAM. Máximo 2 recomendado para 16 GB.").size(11.0).color(t.text_low));
        });
        ui.add_space(14.0);

        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            ui.checkbox(&mut self.kb_mouse, "Teclado e mouse como gamepad");
            ui.label(egui::RichText::new("WASD = analógico esquerdo, mouse = direito, botões do mouse = gatilhos.").size(11.0).color(t.text_low));
        });
        ui.add_space(16.0);

        if ui.add(t.button_primary("💾 Salvar configuração")).clicked() {
            if let Some(g) = self.games.first().cloned() {
                self.save_config(&g.path);
            } else {
                self.toast_warn("Nenhum jogo detectado");
            }
        }
    }

    fn page_about(&mut self, ui: &mut egui::Ui) {
        let t = self.theme.clone();
        ui.label(egui::RichText::new("XSTL v0.1.0").strong().size(26.0).color(t.text_hi));
        ui.add_space(6.0);
        ui.label(egui::RichText::new("Camada de compatibilidade Xbox Series X|S → Windows.").size(14.0).color(t.text_mid));
        ui.add_space(14.0);
        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            ui.label(egui::RichText::new("Funcional").strong().size(15.0).color(t.ok));
            ui.label(egui::RichText::new("PE Loader, shaders (RDNA2→DXIL), DirectStorage, D3D12.X, VFS, kernelx, GameInput, XAudio2, Bink2, UI, config salva em xstl.toml, env vars aplicadas no launch.").size(12.0).color(t.text_mid));
        });
        ui.add_space(10.0);
        t.card_frame(t.bg_card).show(ui, |ui| {
            ui.set_width(ui.available_width() - 40.0);
            ui.label(egui::RichText::new("Em construção (stub)").strong().size(15.0).color(t.warn));
            ui.label(egui::RichText::new("Hardware DXR real, Upscaling (DLSS/XeSS) via FFI, Audio AcpHal completo, Discord RPC, Xbox Mode toggle.").size(12.0).color(t.text_mid));
        });
        ui.add_space(14.0);
        ui.label(egui::RichText::new("Baseado no XCL (GPL-3.0). XSTL não contém arquivos, ativos ou chaves de jogos nem da Microsoft.").size(11.0).color(t.text_low));
    }
}

pub fn run_ui() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 760.0])
            .with_title("XSTL — Xbox Series Translation Layer"),
        ..Default::default()
    };
    eframe::run_native("XSTL", options, Box::new(|cc| Ok(Box::new(EguiXstlApp::new(cc)))))
}