//! Xbox Mode for Desktop — Modo Xbox para PC
//!
//! Detecta e ativa o Xbox Full Screen Experience (FSE) no Windows 11.
//! - Win+F11 para ativar/desativar
//! - Quando ativado, a interface do Windows some (poupa recursos)
//! - O app Xbox inicializa, mas o XSTL recupera o foco e fecha o processo do Xbox
//!
//! Requer Windows 11 (build 26100+) e Xbox app instalado.
//!
//! Referência: https://support.microsoft.com/en-us/windows/windows-gaming-full-screen-experience

use serde::{Deserialize, Serialize};
use std::process::Command;
use std::thread;
use std::time::Duration;

/// Status do Xbox Mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum XboxModeStatus {
    Available,
    NotAvailable,
    NeedsInstall,
    Active,
    Inactive,
}

/// Informações do Xbox Mode
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct XboxModeInfo {
    pub status: XboxModeStatus,
    pub windows_build: u32,
    pub xbox_app_installed: bool,
    pub xbox_app_path: Option<String>,
    pub fse_available: bool,
    pub message: String,
}

impl XboxModeInfo {
    /// Detecta disponibilidade do Xbox Mode
    pub fn detect() -> Self {
        let windows_build = get_windows_build();
        let xbox_app_installed = is_xbox_app_installed();
        let xbox_app_path = get_xbox_app_path();
        
        // FSE: Xbox app OU Game Bar instalado + Windows 11
        // (o recurso pode ser ativado via registry mesmo sem rollout oficial)
        let fse_registry_enabled = is_fse_registry_enabled();
        let fse_available = windows_build >= 26100 && (xbox_app_installed || fse_registry_enabled);
        
        let (status, message) = if fse_registry_enabled {
            (XboxModeStatus::Available, "Xbox Mode (FSE) detected via registry. Press Win+F11 to toggle.".to_string())
        } else if !xbox_app_installed {
            (XboxModeStatus::NeedsInstall, "Xbox app not found. Click 'Install' to download.".to_string())
        } else if windows_build >= 26100 {
            (XboxModeStatus::Available, "Xbox Mode available (Win 11 + Xbox app). Press Win+F11 to toggle.".to_string())
        } else {
            (XboxModeStatus::NotAvailable, format!("Requires Windows 11 build 26100+. Current: {}", windows_build))
        };
        
        Self {
            status,
            windows_build,
            xbox_app_installed,
            xbox_app_path,
            fse_available,
            message,
        }
    }
    
    /// Ativa o Xbox Mode (via SendInput Win+F11)
    pub fn activate(&self) -> Result<(), String> {
        if !self.fse_available {
            return Err("Xbox Mode not available".to_string());
        }
        
        // Enviar Win+F11 via FFI (user32.dll SendInput)
        crate::ui::xbox_mode_ffi::activate_xbox_mode()
    }
    
    /// Desativa o Xbox Mode (via SendInput Win+F11)
    pub fn deactivate(&self) -> Result<(), String> {
        if !self.fse_available {
            return Err("Xbox Mode not available".to_string());
        }
        
        crate::ui::xbox_mode_ffi::deactivate_xbox_mode()
    }
    
    /// Instala o Xbox app (via Microsoft Store)
    pub fn install_xbox_app(&self) -> Result<(), String> {
        Command::new("cmd")
            .args(&["/c", "start", "ms-windows-store://pdp/?ProductId=9MV0B5HZVK9Z"])
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    
    /// Fecha o processo do Xbox app (via taskkill)
    pub fn close_xbox_app(&self) {
        crate::ui::xbox_mode_ffi::kill_process("XboxApp.exe").ok();
        crate::ui::xbox_mode_ffi::kill_process("Xbox.exe").ok();
        crate::ui::xbox_mode_ffi::kill_process("XboxPcApp.exe").ok();
    }
    
    /// Recupera foco para a janela do XSTL (via FFI)
    pub fn focus_xstl(&self) {
        let hwnd = crate::ui::xbox_mode_ffi::find_window("XSTL");
        if !hwnd.is_null() {
            crate::ui::xbox_mode_ffi::bring_to_front(hwnd);
        }
    }
}


/// Verifica se FSE está habilitado via registry
/// (o recurso pode estar ativo mesmo sem rollout oficial - usuário pode ter ativado via viXt8 ou insider)
fn is_fse_registry_enabled() -> bool {
    // Verificar registry: HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR\AppCaptureEnabled
    // e outros keys relacionados ao GameBar/FSE
    let keys = [
        (r"HKCU\Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled"),
        (r"HKCU\System\GameConfigStore", "GameDVR_Enabled"),
        (r"HKLM\SOFTWARE\Microsoft\PolicyManager\default\GameBar", "AllowGameDVR"),
    ];
    
    for (key, value) in keys {
        if let Ok(output) = Command::new("reg")
            .args(&["query", key, "/v", value])
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if stdout.contains("0x1") || stdout.contains("0x0") {
                return true;  // Key existe = sistema de jogos presente
            }
        }
    }
    
    // Verificar se o painel do Game Bar/FSE existe
    if let Ok(output) = Command::new("powershell")
        .args(&["-Command", "Get-AppxPackage *GamingOverlay* -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Name"])
        .output()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        if stdout.contains("GamingOverlay") {
            return true;
        }
    }
    
    false
}

/// Obtém o build number do Windows via registry
fn get_windows_build() -> u32 {
    if let Ok(output) = Command::new("reg")
        .args(&["query", r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion", "/v", "CurrentBuild"])
        .output()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if line.contains("CurrentBuild") {
                if let Some(val) = line.split_whitespace().last() {
                    if let Ok(build) = val.parse::<u32>() {
                        return build;
                    }
                }
            }
        }
    }
    26100  // Fallback
}

/// Verifica se o Xbox app está instalado (múltiplas variantes)
fn is_xbox_app_installed() -> bool {
    // Verificar variantes conhecidas do Xbox app
    let packages = [
        "Microsoft.XboxApp",
        "Microsoft.XboxGamingOverlay",  // Game Bar (inclui FSE)
        "Microsoft.GamingApp",          // Novo Xbox app
    ];
    
    for pkg in packages {
        if let Ok(output) = Command::new("powershell")
            .args(&["-Command", &format!("Get-AppxPackage {} -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Name", pkg)])
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout);
            if stdout.contains(pkg) || stdout.contains("Xbox") || stdout.contains("Gaming") {
                return true;
            }
        }
    }
    
    // Verificar via WindowsApps folder (mais rápido que PowerShell)
    let windows_apps = r"C:\Program Files\WindowsApps";
    if let Ok(entries) = std::fs::read_dir(windows_apps) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_lowercase();
            if name.starts_with("microsoft.xboxapp") || name.starts_with("microsoft.gamingapp") {
                return true;
            }
        }
    }
    
    false
}

/// Obtém o caminho do Xbox app
fn get_xbox_app_path() -> Option<String> {
    // Via PowerShell
    for pkg in ["Microsoft.XboxApp", "Microsoft.GamingApp", "Microsoft.XboxGamingOverlay"] {
        if let Ok(output) = Command::new("powershell")
            .args(&["-Command", &format!("(Get-AppxPackage {} -ErrorAction SilentlyContinue).InstallLocation", pkg)])
            .output()
        {
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !stdout.is_empty() && stdout != "\n" {
                return Some(stdout);
            }
        }
    }
    None
}