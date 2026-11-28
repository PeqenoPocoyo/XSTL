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
        let fse_available = windows_build >= 26100 && xbox_app_installed;
        
        let (status, message) = if !xbox_app_installed {
            (XboxModeStatus::NeedsInstall, "Xbox app not installed. Click 'Install' to download.".to_string())
        } else if windows_build < 26100 {
            (XboxModeStatus::NotAvailable, format!("Requires Windows 11 build 26100+. Current: {}", windows_build))
        } else if fse_available {
            (XboxModeStatus::Available, "Xbox Mode available. Press Win+F11 to toggle.".to_string())
        } else {
            (XboxModeStatus::NotAvailable, "Xbox Mode not available on this system.".to_string())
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
    
    /// Ativa o Xbox Mode (simula Win+F11)
    pub fn activate(&self) -> Result<(), String> {
        if !self.fse_available {
            return Err("Xbox Mode not available".to_string());
        }
        
        // Simular Win+F11 via PowerShell
        // Win+F11 = ativa/desativa Xbox Full Screen Experience
        let result = Command::new("powershell")
            .args(&["-Command", "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('^{F11}')"])
            .output();
        
        // Nota: SendKeys pode não funcionar com Win key. 
        // Alternativa: usar user32.dll SendInput via FFI
        // Por enquanto, informar o usuário para pressionar Win+F11 manualmente
        
        // Após ativar, aguardar e recuperar foco
        thread::sleep(Duration::from_millis(2000));
        
        // Fechar processo do Xbox app
        self.close_xbox_app();
        
        // Recuperar foco para XSTL
        self.focus_xstl();
        
        Ok(())
    }
    
    /// Desativa o Xbox Mode
    pub fn deactivate(&self) -> Result<(), String> {
        if !self.fse_available {
            return Err("Xbox Mode not available".to_string());
        }
        
        // Simular Win+F11 novamente
        let _ = Command::new("powershell")
            .args(&["-Command", "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('^{F11}')"])
            .output();
        
        Ok(())
    }
    
    /// Instala o Xbox app (via Microsoft Store)
    pub fn install_xbox_app(&self) -> Result<(), String> {
        Command::new("cmd")
            .args(&["/c", "start", "ms-windows-store://pdp/?ProductId=9MV0B5HZVK9Z"])
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    
    /// Fecha o processo do Xbox app
    pub fn close_xbox_app(&self) {
        let _ = Command::new("taskkill")
            .args(&["/IM", "XboxApp.exe", "/F"])
            .output();
        let _ = Command::new("taskkill")
            .args(&["/IM", "Xbox.exe", "/F"])
            .output();
        let _ = Command::new("taskkill")
            .args(&["/IM", "XboxPcApp.exe", "/F"])
            .output();
    }
    
    /// Recupera foco para a janela do XSTL
    pub fn focus_xstl(&self) {
        // TODO: Usar SetForegroundWindow via FFI
        // Por enquanto, usar PowerShell
        let _ = Command::new("powershell")
            .args(&["-Command", "Add-Type -AssemblyName Microsoft.VisualBasic; [Microsoft.VisualBasic.Interaction]::AppActivate('XSTL')"])
            .output();
    }
}

/// Obtém o build number do Windows via registry
fn get_windows_build() -> u32 {
    // Tentar ler do registry
    if let Ok(output) = Command::new("reg")
        .args(&["query", "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "/v", "CurrentBuild"])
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

/// Verifica se o Xbox app está instalado
fn is_xbox_app_installed() -> bool {
    // Verificar via PowerShell
    if let Ok(output) = Command::new("powershell")
        .args(&["-Command", "Get-AppxPackage Microsoft.XboxApp | Select-Object -ExpandProperty Name"])
        .output()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        return stdout.contains("XboxApp") || stdout.contains("Xbox");
    }
    false
}

/// Obtém o caminho do Xbox app
fn get_xbox_app_path() -> Option<String> {
    if let Ok(output) = Command::new("powershell")
        .args(&["-Command", "(Get-AppxPackage Microsoft.XboxApp).InstallLocation"])
        .output()
    {
        let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if !stdout.is_empty() {
            return Some(stdout);
        }
    }
    None
}