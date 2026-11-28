path = r'D:\XSTL\crates\xstl\src\ui\egui_app.rs'
with open(path, 'r') as f:
    content = f.read()

# 1. Add XboxMode to UiState enum
content = content.replace(
    "    About,\n}",
    "    About,\n    XboxMode,\n}"
)

# 2. Add XboxMode to nav items
content = content.replace(
    '                ("ℹ About", UiState::About),\n            ];',
    '                ("ℹ About", UiState::About),\n                ("🎮 Xbox Mode", UiState::XboxMode),\n            ];'
)

# 3. Add match case for XboxMode
content = content.replace(
    "                UiState::About => self.show_about(ui),\n            }",
    "                UiState::About => self.show_about(ui),\n                UiState::XboxMode => self.show_xbox_mode(ui),\n            }"
)

# 4. Add show_xbox_mode method before show_about
method = '''
    fn show_xbox_mode(&mut self, ui: &mut egui::Ui) {
        ui.heading("Xbox Mode for Desktop");
        ui.label("Xbox Full Screen Experience (FSE) - Windows 11");
        ui.add_space(16.0);
        
        let info = crate::ui::xbox_mode::XboxModeInfo::detect();
        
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
    
'''

content = content.replace(
    "    fn show_about(&mut self, ui: &mut egui::Ui) {",
    method + "    fn show_about(&mut self, ui: &mut egui::Ui) {"
)

with open(path, 'w') as f:
    f.write(content)
print('Done')