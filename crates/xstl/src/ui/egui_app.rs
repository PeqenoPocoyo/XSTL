//! XSTL Egui App — Interface gráfica real completa
//!
//! Interface inspirada no Xbox, estilo moderno (Apple/EGO/Xbox).
//! Todos os parâmetros ajustáveis acessíveis com descrições.

use crate::ui::theme::XstlTheme;
use crate::ui::app::XstlApp;
use crate::ui::graphics::GraphicsConfig;
use crate::ui::profiles::ProfileManager;
use crate::ui::game_selector::GameDetector;
use crate::config::game_profile::GameProfile;
use crate::config::legacy_config::Config;
use eframe::egui;
use std::os::windows::process::CommandExt;

/// Estado da UI
#[derive(Debug, Clone, PartialEq)]
pub enum UiState {
    Home,
    GameSelection,
    GameConfig,
    Profiles,
    Settings,
    Performance,
    Audio,
    Network,
    About,
    XboxMode,
}

/// Aplicação egui completa
pub struct EguiXstlApp {
    pub app: XstlApp,
    pub ui_state: UiState,
    pub theme: XstlTheme,
    
    // Graphics
    pub graphics_preset: usize,
    pub ray_tracing: bool,
    pub rt_reflections: bool,
    pub rt_shadows: bool,
    pub rt_ao: bool,
    pub rt_gi: bool,
    pub upscaling_tech: usize,
    pub frame_gen: bool,
    pub resolution_idx: usize,
    pub fullscreen: bool,
    pub vsync: bool,
    pub frame_cap: u32,
    
    // Advanced graphics
    pub aniso: usize,
    pub msaa: usize,
    pub taa: bool,
    pub motion_blur: bool,
    pub dof: bool,
    pub ao: bool,
    pub bloom: bool,
    pub lens_flare: bool,
    pub chromatic: bool,
    pub film_grain: bool,
    pub vrs: bool,
    pub mesh_shaders: bool,
    
    // Performance
    pub compile_threads: u32,
    pub max_ram_percent: u32,
    pub batch_size: u32,
    pub batch_delay_ms: u32,
    pub psa_cache: bool,
    pub cpu_throttle: u32,
    
    // Console
    pub device_type: usize,
    pub sandbox_id: usize,
    pub gamertag: String,
    pub title_memory: usize,
    pub uma_mb: u32,
    pub pls_mb: u32,
    
    // Graphics API
    pub graphics_api: usize,
    pub d3d12_debug: bool,
    pub raytracing_mode: usize,
    
    // Window
    pub window_width: u32,
    pub window_height: u32,
    
    // Input
    pub keyboard_mouse: bool,
    pub mouse_sensitivity: f32,
    
    // Network
    pub xbox_live_tokens: bool,
    
    // Logging
    pub log_level: usize,
    pub log_to_stderr: bool,
    
    // Audio
    pub audio_enabled: bool,
    pub spatial_audio: bool,
    pub master_volume: f32,
    pub sample_rate: usize,
    
    // Game
    pub selected_game: Option<String>,
    pub games: Vec<crate::ui::game_selector::DetectedGame>,
    pub xbox_mode_info: Option<crate::ui::xbox_mode::XboxModeInfo>,
    pub xbox_mode_cached: bool,
}

impl EguiXstlApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut style = (*cc.egui_ctx.style()).clone();
        style.visuals.dark_mode = true;
        style.visuals.window_fill = egui::Color32::from_rgb(10, 10, 15);
        style.visuals.panel_fill = egui::Color32::from_rgb(20, 20, 31);
        style.visuals.faint_bg_color = egui::Color32::from_rgb(30, 30, 46);
        style.visuals.extreme_bg_color = egui::Color32::from_rgb(10, 10, 15);
        style.visuals.selection.bg_fill = egui::Color32::from_rgb(16, 124, 16);
        cc.egui_ctx.set_style(style);
        
        let profiles_dir = dirs_home().join(".xstl").join("profiles");
        let cache_dir = dirs_home().join(".xstl").join("cache");
        
        Self {
            app: XstlApp::new(),
            ui_state: UiState::Home,
            theme: XstlTheme::default(),
            
            graphics_preset: 2,
            ray_tracing: true,
            rt_reflections: true,
            rt_shadows: true,
            rt_ao: true,
            rt_gi: true,
            upscaling_tech: 0,
            frame_gen: false,
            resolution_idx: 1,
            fullscreen: false,
            vsync: true,
            frame_cap: 0,
            
            aniso: 4,
            msaa: 0,
            taa: true,
            motion_blur: true,
            dof: true,
            ao: true,
            bloom: true,
            lens_flare: true,
            chromatic: false,
            film_grain: false,
            vrs: true,
            mesh_shaders: true,
            
            compile_threads: 4,
            max_ram_percent: 80,
            batch_size: 100,
            batch_delay_ms: 500,
            psa_cache: true,
            cpu_throttle: 0,
            
            device_type: 0,
            sandbox_id: 0,
            gamertag: "PeqenoPocoyo".to_string(),
            title_memory: 0,
            uma_mb: 0,
            pls_mb: 0,
            
            graphics_api: 0,
            d3d12_debug: false,
            raytracing_mode: 0,
            
            window_width: 1920,
            window_height: 1080,
            
            keyboard_mouse: true,
            mouse_sensitivity: 1.0,
            
            xbox_live_tokens: false,
            
            log_level: 2,
            log_to_stderr: true,
            
            audio_enabled: true,
            spatial_audio: true,
            master_volume: 1.0,
            sample_rate: 1,
            
            selected_game: None,
            games: GameDetector::new().scan(),
            xbox_mode_info: None,
            xbox_mode_cached: false,
        }
    }
}

impl eframe::App for EguiXstlApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Top bar
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("XSTL").size(24.0).color(egui::Color32::from_rgb(16, 124, 16)));
                ui.label(egui::RichText::new("Xbox Series Translation Layer").size(12.0).color(egui::Color32::from_rgb(160, 160, 176)));
                
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new("GPU: AMD Radeon RX 7600 (8GB)").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
                });
            });
        });
        
        // Side panel
        egui::SidePanel::left("side_panel").min_width(180.0).show(ctx, |ui| {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Navigation").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(8.0);
            
            let nav_items = [
                ("🏠 Home", UiState::Home),
                ("🎮 Games", UiState::GameSelection),
                ("👤 Profiles", UiState::Profiles),
                ("⚙ Settings", UiState::Settings),
                ("⚡ Performance", UiState::Performance),
                ("🔊 Audio", UiState::Audio),
                ("🌐 Network", UiState::Network),
                ("ℹ About", UiState::About),
                ("🎮 Xbox Mode", UiState::XboxMode),
            ];
            
            for (label, state) in &nav_items {
                if ui.selectable_label(self.ui_state == *state, *label).clicked() {
                    self.ui_state = state.clone();
                }
                ui.add_space(2.0);
            }
        });
        
        // Central panel
        egui::CentralPanel::default().show(ctx, |ui| {
            match self.ui_state {
                UiState::Home => self.show_home(ui),
                UiState::GameSelection => self.show_game_selection(ui),
                UiState::GameConfig => self.show_game_config(ui),
                UiState::Profiles => self.show_profiles(ui),
                UiState::Settings => self.show_settings(ui),
                UiState::Performance => self.show_performance(ui),
                UiState::Audio => self.show_audio(ui),
                UiState::Network => self.show_network(ui),
                UiState::About => self.show_about(ui),
                UiState::XboxMode => self.show_xbox_mode(ui),
            }
        });
        
        ctx.request_repaint();
    }
}

impl EguiXstlApp {
    fn show_home(&mut self, ui: &mut egui::Ui) {
        ui.heading("Welcome to XSTL");
        ui.label("Xbox Series X|S games running natively on Windows PC");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button("🔄 Rescan Games").clicked() {
                self.games = GameDetector::new().scan();
            }
        });
        ui.add_space(8.0);
        
        // Quick stats
        ui.group(|ui| {
            ui.label(egui::RichText::new("System Info").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.label("GPU: AMD Radeon RX 7600 (8GB VRAM)");
            ui.label("CPU: AMD/Intel (auto-detect)");
            ui.label("RAM: 16 GB DDR4");
            ui.label("Storage: NVMe SSD");
        });
        
        ui.add_space(16.0);
        
        // Quick actions
        ui.horizontal(|ui| {
            if ui.button("🎮 Launch Game").clicked() {
                self.ui_state = UiState::GameSelection;
            }
            if ui.button("⚙ Quick Settings").clicked() {
                self.ui_state = UiState::Settings;
            }
        });
        
        ui.add_space(16.0);
        
        // Detected games
        ui.label(egui::RichText::new("Detected Games").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
        ui.add_space(8.0);
        
        if self.games.is_empty() {
            self.games = GameDetector::new().scan();
        }
        
        if self.games.is_empty() {
            ui.label("No games detected. Add game folders to scan paths in Settings.");
        } else {
            let games = self.games.clone();
            for game in &games {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(&game.display_name).size(16.0));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let status_text = match game.status {
                                crate::ui::game_selector::GameStatus::Ready => "Ready",
                                crate::ui::game_selector::GameStatus::NeedsConfig => "Needs Config",
                                crate::ui::game_selector::GameStatus::Incompatible => "Incompatible",
                                crate::ui::game_selector::GameStatus::Updating => "Updating",
                            };
                            let color = match game.status {
                                crate::ui::game_selector::GameStatus::Ready => egui::Color32::from_rgb(48, 209, 88),
                                crate::ui::game_selector::GameStatus::NeedsConfig => egui::Color32::from_rgb(255, 214, 10),
                                _ => egui::Color32::from_rgb(255, 69, 58),
                            };
                            ui.label(egui::RichText::new(status_text).color(color));
                        });
                    });
                    
                    ui.label(egui::RichText::new(&game.path.display().to_string()).size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
                    
                    ui.horizontal(|ui| {
                        if ui.button("⚙ Configure").clicked() {
                            self.selected_game = Some(game.game_id.clone());
                            self.ui_state = UiState::GameConfig;
                        }
                        if ui.button("▶ Launch").clicked() {
                            self.launch_game(&game.path.clone());
                        }
                    });
                });
                ui.add_space(8.0);
            }
        }
    }
    
    fn launch_game(&mut self, game_path: &std::path::PathBuf) {
        // Launch the game in a new visible console window.
        // Note: no CREATE_NO_WINDOW here — the game needs its own window.
        let xstl_exe = std::env::current_exe()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| "xstl.exe".to_string());
        let game_path_str = game_path.display().to_string();
        
        // Use cmd /c start with the xstl.exe directly (no title window needed)
        let result = std::process::Command::new("cmd")
            .args(&["/c", "start", "", &xstl_exe, "run", &game_path_str])
            .spawn();
        
        match result {
            Ok(_) => {}
            Err(e) => {
                // Fallback: run xstl.exe directly (inherits our console)
                let _ = std::process::Command::new(&xstl_exe)
                    .arg("run")
                    .arg(&game_path_str)
                    .spawn();
                eprintln!("launch via cmd failed ({}), tried direct spawn", e);
            }
        }
    }
    
    fn show_game_selection(&mut self, ui: &mut egui::Ui) {
        ui.heading("Game Selection");
        ui.label("Select a game to configure and launch");
        ui.add_space(16.0);
        
        if self.games.is_empty() {
            self.games = GameDetector::new().scan();
        }
        
        let games = self.games.clone();
        for game in &games {
            ui.group(|ui| {
                ui.label(egui::RichText::new(&game.display_name).size(16.0));
                ui.label(egui::RichText::new(&game.path.display().to_string()).size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
                
                ui.horizontal(|ui| {
                    if ui.button("Configure").clicked() {
                        self.selected_game = Some(game.game_id.clone());
                        self.ui_state = UiState::GameConfig;
                    }
                    if ui.button("Launch").clicked() {
                        self.launch_game(&game.path.clone());
                    }
                });
            });
            ui.add_space(8.0);
        }
    }
    
    fn show_game_config(&mut self, ui: &mut egui::Ui) {
        ui.heading("Game Configuration");
        ui.label("Configure graphics and settings before launching");
        ui.add_space(16.0);
        
        // Graphics Preset
        ui.group(|ui| {
            ui.label(egui::RichText::new("Graphics Preset").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            let presets = ["Low (8GB VRAM)", "Medium (8-12GB)", "High (12GB+)", "Ultra (16GB+)", "Custom"];
            egui::ComboBox::from_label("Preset")
                .selected_text(presets[self.graphics_preset])
                .show_ui(ui, |ui| {
                    for (i, preset) in presets.iter().enumerate() {
                        ui.selectable_value(&mut self.graphics_preset, i, *preset);
                    }
                });
            
            ui.label(egui::RichText::new("Low: Disables ray tracing, low textures (ideal for 8GB VRAM)").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
        });
        
        ui.add_space(8.0);
        
        // Resolution
        ui.group(|ui| {
            ui.label(egui::RichText::new("Resolution").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            let resolutions = ["1280x720", "1920x1080", "2560x1440", "3840x2160"];
            egui::ComboBox::from_label("Resolution")
                .selected_text(resolutions[self.resolution_idx])
                .show_ui(ui, |ui| {
                    for (i, res) in resolutions.iter().enumerate() {
                        ui.selectable_value(&mut self.resolution_idx, i, *res);
                    }
                });
            
            ui.checkbox(&mut self.fullscreen, "Fullscreen");
            ui.checkbox(&mut self.vsync, "VSync");
            
            ui.horizontal(|ui| {
                ui.label("Frame Cap:");
                ui.add(egui::DragValue::new(&mut self.frame_cap).range(0..=240));
                ui.label(egui::RichText::new("(0 = unlimited)").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            });
        });
        
        ui.add_space(8.0);
        
        // Ray Tracing
        ui.group(|ui| {
            ui.label(egui::RichText::new("Ray Tracing").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            ui.checkbox(&mut self.ray_tracing, "Enable Ray Tracing");
            if self.ray_tracing {
                ui.indent("rt", |ui| {
                    ui.checkbox(&mut self.rt_reflections, "Reflections");
                    ui.checkbox(&mut self.rt_shadows, "Shadows");
                    ui.checkbox(&mut self.rt_ao, "Ambient Occlusion");
                    ui.checkbox(&mut self.rt_gi, "Global Illumination");
                });
            }
            
            ui.label(egui::RichText::new("Disable for 8GB VRAM to improve performance").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
        });
        
        ui.add_space(8.0);
        
        // Upscaling
        ui.group(|ui| {
            ui.label(egui::RichText::new("Upscaling").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            let upscalers = ["Auto", "FSR 4 (Native)", "FSR 3.1", "DLSS", "XeSS", "Off"];
            egui::ComboBox::from_label("Technology")
                .selected_text(upscalers[self.upscaling_tech])
                .show_ui(ui, |ui| {
                    for (i, upscaler) in upscalers.iter().enumerate() {
                        ui.selectable_value(&mut self.upscaling_tech, i, *upscaler);
                    }
                });
            
            ui.checkbox(&mut self.frame_gen, "Frame Generation");
            
            ui.label(egui::RichText::new("FSR 4: Native on RX 7000+. FSR 3→4: Via OptiScaler on older GPUs").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
        });
        
        ui.add_space(8.0);
        
        // Advanced Settings
        ui.group(|ui| {
            ui.label(egui::RichText::new("Advanced Settings").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            ui.collapsing("Quality", |ui| {
                let aniso_options = ["Off", "2x", "4x", "8x", "16x"];
                egui::ComboBox::from_label("Anisotropic Filtering")
                    .selected_text(aniso_options[self.aniso])
                    .show_ui(ui, |ui| {
                        for (i, opt) in aniso_options.iter().enumerate() {
                            ui.selectable_value(&mut self.aniso, i, *opt);
                        }
                    });
                
                let msaa_options = ["Off", "2x", "4x", "8x"];
                egui::ComboBox::from_label("MSAA")
                    .selected_text(msaa_options[self.msaa])
                    .show_ui(ui, |ui| {
                        for (i, opt) in msaa_options.iter().enumerate() {
                            ui.selectable_value(&mut self.msaa, i, *opt);
                        }
                    });
                
                ui.checkbox(&mut self.taa, "TAA (Temporal Anti-Aliasing)");
                ui.checkbox(&mut self.motion_blur, "Motion Blur");
                ui.checkbox(&mut self.dof, "Depth of Field");
                ui.checkbox(&mut self.ao, "Ambient Occlusion");
                ui.checkbox(&mut self.bloom, "Bloom");
                ui.checkbox(&mut self.lens_flare, "Lens Flare");
                ui.checkbox(&mut self.chromatic, "Chromatic Aberration");
                ui.checkbox(&mut self.film_grain, "Film Grain");
                ui.checkbox(&mut self.vrs, "VRS (Variable Rate Shading)");
                ui.checkbox(&mut self.mesh_shaders, "Mesh Shaders");
            });
        });
        
        ui.add_space(16.0);
        
        // Launch button
        ui.horizontal(|ui| {
            if ui.button(egui::RichText::new("▶ Launch Game").size(16.0)).clicked() {
                // Launch
            }
            if ui.button("💾 Save Config").clicked() {
                // Save
            }
            if ui.button("◀ Back").clicked() {
                self.ui_state = UiState::GameSelection;
            }
        });
    }
    
    fn show_profiles(&mut self, ui: &mut egui::Ui) {
        ui.heading("Profiles");
        ui.label("Manage user profiles");
        ui.add_space(16.0);
        
        // Profile list
        let profile_data: Vec<(String, String, String)> = self.app.profile_manager.list_profiles()
            .iter()
            .map(|p| (p.id.clone(), p.display_name.clone(), p.created_at.clone()))
            .collect();
        for (id, name, created) in &profile_data {
            ui.group(|ui| {
                ui.label(egui::RichText::new(name).size(16.0));
                ui.label(egui::RichText::new(format!("Created: {}", created)).size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
                
                if ui.button("Activate").clicked() {
                    let _ = self.app.profile_manager.activate_profile(id);
                }
            });
            ui.add_space(8.0);
        }
        
        ui.add_space(16.0);
        
        // Create new profile
        ui.group(|ui| {
            ui.label(egui::RichText::new("Create New Profile").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            // TODO: Input fields
            if ui.button("Create").clicked() {
                // Create profile
            }
        });
    }
    
    fn show_settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.label("Global XSTL settings");
        ui.add_space(16.0);
        
        // Console settings
        ui.group(|ui| {
            ui.label(egui::RichText::new("Console").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            let device_types = ["Xbox Series X (Anaconda)", "Xbox Series S (Lockhart)"];
            egui::ComboBox::from_label("Device Type")
                .selected_text(device_types[self.device_type])
                .show_ui(ui, |ui| {
                    for (i, dt) in device_types.iter().enumerate() {
                        ui.selectable_value(&mut self.device_type, i, *dt);
                    }
                });
            ui.label(egui::RichText::new("Console type reported to the game").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            
            let sandbox_options = ["RETAIL (Production)", "DEVKIT (Development)"];
            egui::ComboBox::from_label("Sandbox")
                .selected_text(sandbox_options[self.sandbox_id])
                .show_ui(ui, |ui| {
                    for (i, sb) in sandbox_options.iter().enumerate() {
                        ui.selectable_value(&mut self.sandbox_id, i, *sb);
                    }
                });
            ui.label(egui::RichText::new("RETAIL = production mode, DEVKIT = development mode").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            
            ui.horizontal(|ui| {
                ui.label("Gamertag:");
                ui.text_edit_singleline(&mut self.gamertag);
            });
            ui.label(egui::RichText::new("Player name reported to the game").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
        });
        
        ui.add_space(8.0);
        
        // Graphics API
        ui.group(|ui| {
            ui.label(egui::RichText::new("Graphics API").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            let apis = ["DirectX 12 (Recommended)", "Vulkan (via vkd3d-proton)"];
            egui::ComboBox::from_label("API")
                .selected_text(apis[self.graphics_api])
                .show_ui(ui, |ui| {
                    for (i, api) in apis.iter().enumerate() {
                        ui.selectable_value(&mut self.graphics_api, i, *api);
                    }
                });
            ui.label(egui::RichText::new("D3D12 is native and recommended for AMD GPUs").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            
            ui.checkbox(&mut self.d3d12_debug, "D3D12 Debug Layer (slower, more info)");
            
            let rt_modes = ["Auto (detect)", "Tier 1.1", "Tier 1.0", "Off"];
            egui::ComboBox::from_label("Raytracing")
                .selected_text(rt_modes[self.raytracing_mode])
                .show_ui(ui, |ui| {
                    for (i, mode) in rt_modes.iter().enumerate() {
                        ui.selectable_value(&mut self.raytracing_mode, i, *mode);
                    }
                });
        });
        
        ui.add_space(8.0);
        
        // Window
        ui.group(|ui| {
            ui.label(egui::RichText::new("Window").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            ui.horizontal(|ui| {
                ui.label("Width:");
                ui.add(egui::DragValue::new(&mut self.window_width).range(640..=7680));
                ui.label("Height:");
                ui.add(egui::DragValue::new(&mut self.window_height).range(480..=4320));
            });
        });
        
        ui.add_space(8.0);
        
        // Input
        ui.group(|ui| {
            ui.label(egui::RichText::new("Input").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            ui.checkbox(&mut self.keyboard_mouse, "Keyboard & Mouse as Gamepad");
            ui.label(egui::RichText::new("WASD = left stick, mouse = right stick, mouse buttons = triggers").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            
            ui.horizontal(|ui| {
                ui.label("Mouse Sensitivity:");
                ui.add(egui::Slider::new(&mut self.mouse_sensitivity, 0.1..=5.0));
            });
        });
        
        ui.add_space(8.0);
        
        // Logging
        ui.group(|ui| {
            ui.label(egui::RichText::new("Logging").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            let log_levels = ["Trace", "Debug", "Info", "Warn", "Error"];
            egui::ComboBox::from_label("Log Level")
                .selected_text(log_levels[self.log_level])
                .show_ui(ui, |ui| {
                    for (i, level) in log_levels.iter().enumerate() {
                        ui.selectable_value(&mut self.log_level, i, *level);
                    }
                });
            ui.label(egui::RichText::new("Higher verbosity = more I/O (use Warn for performance)").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            
            ui.checkbox(&mut self.log_to_stderr, "Log to stderr (console)");
        });
    }
    
    fn show_performance(&mut self, ui: &mut egui::Ui) {
        ui.heading("Performance");
        ui.label("Shader/pipeline compilation settings");
        ui.add_space(16.0);
        
        ui.group(|ui| {
            ui.label(egui::RichText::new("Compilation").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            ui.horizontal(|ui| {
                ui.label("Compile Threads:");
                ui.add(egui::DragValue::new(&mut self.compile_threads).range(1..=16));
            });
            ui.label(egui::RichText::new("Number of threads for shader/pipeline compilation. Lower = less CPU/RAM usage, slower. Recommended: 4 for 8GB RAM, 8 for 16GB+").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            
            ui.horizontal(|ui| {
                ui.label("Max RAM %:");
                ui.add(egui::Slider::new(&mut self.max_ram_percent, 50..=95));
            });
            ui.label(egui::RichText::new("Pause compilation when RAM usage exceeds this percentage. 0 = no limit.").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            
            ui.horizontal(|ui| {
                ui.label("Batch Size:");
                ui.add(egui::DragValue::new(&mut self.batch_size).range(10..=500));
            });
            ui.label(egui::RichText::new("Number of PSOs to process per batch. Lower = less memory pressure.").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            
            ui.horizontal(|ui| {
                ui.label("Batch Delay (ms):");
                ui.add(egui::DragValue::new(&mut self.batch_delay_ms).range(0..=5000));
            });
            ui.label(egui::RichText::new("Delay between batches in milliseconds. Higher = less CPU pressure, slower.").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            
            ui.checkbox(&mut self.psa_cache, "PSO Cache (disk)");
            ui.label(egui::RichText::new("Cache compiled PSOs to disk. First run is slow, subsequent runs are fast.").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            
            ui.horizontal(|ui| {
                ui.label("CPU Throttle %:");
                ui.add(egui::Slider::new(&mut self.cpu_throttle, 0..=90));
            });
            ui.label(egui::RichText::new("Throttle CPU usage during compilation. 0 = no throttle, 50 = 50% throttle.").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
        });
        
        ui.add_space(16.0);
        
        // Memory info
        ui.group(|ui| {
            ui.label(egui::RichText::new("Memory").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            ui.label("Title Memory (MiB): 0 = auto (13824 for Series X)");
            ui.label("UMA (MiB): 0 = auto (4095 for advanced)");
            ui.label("PLS (MiB): 0 = auto (2048)");
            ui.label(egui::RichText::new("Leave at 0 for automatic detection").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
        });
    }
    
    fn show_audio(&mut self, ui: &mut egui::Ui) {
        ui.heading("Audio");
        ui.label("Audio configuration");
        ui.add_space(16.0);
        
        ui.group(|ui| {
            ui.label(egui::RichText::new("Audio Engine").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            ui.checkbox(&mut self.audio_enabled, "Enable Audio");
            ui.checkbox(&mut self.spatial_audio, "Spatial Audio (HRTF)");
            
            ui.horizontal(|ui| {
                ui.label("Master Volume:");
                ui.add(egui::Slider::new(&mut self.master_volume, 0.0..=1.0));
            });
            
            let sample_rates = ["44100 Hz", "48000 Hz", "96000 Hz"];
            egui::ComboBox::from_label("Sample Rate")
                .selected_text(sample_rates[self.sample_rate])
                .show_ui(ui, |ui| {
                    for (i, sr) in sample_rates.iter().enumerate() {
                        ui.selectable_value(&mut self.sample_rate, i, *sr);
                    }
                });
            
            ui.label(egui::RichText::new("XAudio2.9 with PCM/float voices, Opus (0x704F), XMA1/XMA2").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
        });
    }
    
    fn show_network(&mut self, ui: &mut egui::Ui) {
        ui.heading("Network");
        ui.label("Network and Xbox Live settings");
        ui.add_space(16.0);
        
        ui.group(|ui| {
            ui.label(egui::RichText::new("Xbox Live").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            ui.checkbox(&mut self.xbox_live_tokens, "Xbox Live Tokens");
            ui.label(egui::RichText::new("If enabled, XSTL generates a placeholder token. Xbox Live servers will reject it (not a real token). Recommended: OFF for offline play.").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            
            ui.add_space(8.0);
            
            ui.label(egui::RichText::new("Note: To use your real Xbox profile, you would need to implement OAuth authentication with Xbox Live. This is not currently supported (no emulator does this).").size(10.0).color(egui::Color32::from_rgb(255, 214, 10)));
        });
    }
    

    fn show_xbox_mode(&mut self, ui: &mut egui::Ui) {
        ui.heading("Xbox Mode for Desktop");
        ui.label("Xbox Full Screen Experience (FSE) - Windows 11");
        ui.add_space(16.0);
        
        if !self.xbox_mode_cached {
            self.xbox_mode_info = Some(crate::ui::xbox_mode::XboxModeInfo::detect());
            self.xbox_mode_cached = true;
        }
        let info = self.xbox_mode_info.clone().unwrap();
        
        ui.group(|ui| {
            ui.label(egui::RichText::new("Status").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            
            let status_color = match info.status {
                crate::ui::xbox_mode::XboxModeStatus::Available => egui::Color32::from_rgb(48, 209, 88),
                crate::ui::xbox_mode::XboxModeStatus::Active => egui::Color32::from_rgb(48, 209, 88),
                crate::ui::xbox_mode::XboxModeStatus::NeedsInstall => egui::Color32::from_rgb(255, 214, 10),
                _ => egui::Color32::from_rgb(255, 69, 58),
            };
            ui.label(egui::RichText::new(&info.message).color(status_color));
            
            ui.add_space(8.0);
            ui.label(format!("Windows Build: {}", info.windows_build));
            ui.label(format!("Xbox App: {}", if info.xbox_app_installed { "Installed" } else { "Not Installed" }));
            ui.label(format!("FSE Available: {}", if info.fse_available { "Yes" } else { "No" }));
        });
        
        ui.add_space(16.0);
        
        match info.status {
            crate::ui::xbox_mode::XboxModeStatus::Available | crate::ui::xbox_mode::XboxModeStatus::Inactive => {
                if ui.button(egui::RichText::new("🎮 Activate Xbox Mode").size(16.0)).clicked() {
                    let _ = info.activate();
                }
                ui.label(egui::RichText::new("Press Win+F11 to toggle, or click above").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
                ui.label(egui::RichText::new("When activated: Windows UI disappears, Xbox app opens (XSTL will close it and regain focus)").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            }
            crate::ui::xbox_mode::XboxModeStatus::NeedsInstall => {
                if ui.button(egui::RichText::new("📥 Install Xbox App").size(16.0)).clicked() {
                    let _ = info.install_xbox_app();
                }
                ui.label(egui::RichText::new("Xbox app not found. Click to open Microsoft Store.").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            }
            crate::ui::xbox_mode::XboxModeStatus::NotAvailable => {
                ui.label(egui::RichText::new("Xbox Mode is not available on this system.").size(14.0).color(egui::Color32::from_rgb(255, 69, 58)));
                ui.label(egui::RichText::new("Requires Windows 11 (build 26100+) and Xbox app installed.").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
            }
            crate::ui::xbox_mode::XboxModeStatus::Active => {
                if ui.button(egui::RichText::new("⏹ Deactivate Xbox Mode").size(16.0)).clicked() {
                    let _ = info.deactivate();
                }
                ui.label(egui::RichText::new("Xbox Mode is active. Press Win+F11 to toggle.").size(10.0).color(egui::Color32::from_rgb(48, 209, 88)));
            }
        }
        
        ui.add_space(16.0);
        
        ui.group(|ui| {
            ui.label(egui::RichText::new("Benefits").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            ui.label("• Windows UI disappears (saves resources)");
            ui.label("• More stable and performant gaming");
            ui.label("• Top-tier interface (Xbox-style)");
            ui.label("• XSTL regains focus automatically");
            ui.label("• Xbox app process is closed automatically");
        });
    }
    
    fn show_about(&mut self, ui: &mut egui::Ui) {
        ui.heading("About XSTL");
        ui.label("Xbox Series Translation Layer");
        ui.add_space(16.0);
        
        ui.group(|ui| {
            ui.label("Version: 0.1.0");
            ui.label("License: GPL-3.0-or-later");
            ui.label("Based on: XCL (xcl-dev/xcl)");
            ui.label("GPU: AMD Radeon RX 7600 (8GB VRAM)");
            ui.label("CPU: AMD/Intel (auto-detect)");
            ui.label("RAM: 16 GB DDR4");
        });
        
        ui.add_space(16.0);
        
        ui.group(|ui| {
            ui.label(egui::RichText::new("References").size(14.0).color(egui::Color32::from_rgb(160, 160, 176)));
            ui.add_space(4.0);
            ui.label("• XCL (xcl-dev/xcl) — Xbox Series X|S → Windows");
            ui.label("• OpenScarlett (OpenCommunityEdition) — Xbox Series X|S compat layer");
            ui.label("• ScarlettX (Freminet) — Xbox Series X|S HLE emulator");
            ui.label("• Xenia — Xbox 360 emulator");
            ui.label("• OptiScaler — Universal upscaling wrapper");
        });
        
        ui.add_space(16.0);
        
        ui.label(egui::RichText::new("XSTL does not contain any game files, Microsoft software, keys, or executables. You must provide your own copy of a game.").size(10.0).color(egui::Color32::from_rgb(96, 96, 112)));
    }
}

pub fn run_ui() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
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
    std::env::var("USERPROFILE").ok()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("C:\\"))
}