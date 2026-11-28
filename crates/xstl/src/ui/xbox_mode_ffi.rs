//! Xbox Mode FFI — SendInput + SetForegroundWindow via user32.dll
//!
//! Implementação real de Win+F11 via SendInput (user32.dll).
//! Recupera foco para XSTL via SetForegroundWindow (nativo, não PowerShell).

use std::ffi::{c_void, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::thread;
use std::time::Duration;

/// Handle de janela
pub type Hwnd = *mut c_void;

/// Virtual key codes
pub const VK_LWIN: u16 = 0x5B;
pub const VK_F11: u16 = 0x7A;

/// Input types
pub const INPUT_KEYBOARD: u32 = 1;
pub const KEYEVENTF_KEYUP: u32 = 0x0002;
pub const KEYEVENTF_EXTENDEDKEY: u32 = 0x0001;

/// INPUT structure
#[repr(C)]
pub struct Input {
    pub r#type: u32,
    pub ki: KeyboardInput,
}

#[repr(C)]
pub struct KeyboardInput {
    pub wVk: u16,
    pub wScan: u16,
    pub dwFlags: u32,
    pub time: u32,
    pub dwExtraInfo: usize,
}

/// FFI declarations for user32.dll
#[link(name = "user32")]
extern "system" {
    fn SendInput(cInputs: u32, pInputs: *const Input, cbSize: i32) -> u32;
    fn FindWindowW(lpClassName: *const u16, lpWindowName: *const u16) -> Hwnd;
    fn FindWindowExW(hwndParent: Hwnd, hwndChildAfter: Hwnd, lpszClass: *const u16, lpszWindow: *const u16) -> Hwnd;
    fn SetForegroundWindow(hWnd: Hwnd) -> i32;
    fn ShowWindow(hWnd: Hwnd, nCmdShow: i32) -> i32;
    fn GetForegroundWindow() -> Hwnd;
    fn SetFocus(hWnd: Hwnd) -> Hwnd;
    fn BringWindowToTop(hWnd: Hwnd) -> i32;
    fn AllowSetForegroundWindow(dwProcessId: u32) -> i32;
    fn GetWindowTextW(hWnd: Hwnd, lpString: *mut u16, nMaxCount: i32) -> i32;
    fn EnumWindows(lpEnumFunc: unsafe extern "system" fn(Hwnd, isize) -> i32, lParam: isize) -> i32;
    fn IsWindowVisible(hWnd: Hwnd) -> i32;
}

/// SW_SHOW constants
pub const SW_RESTORE: i32 = 9;
pub const SW_SHOW: i32 = 5;
pub const ASFW_ANY: u32 = 0xFFFFFFFF;

/// Envia Win+F11 (ativa/desativa Xbox Mode)
pub fn send_win_f11() -> Result<(), String> {
    let inputs = [
        Input {
            r#type: INPUT_KEYBOARD,
            ki: KeyboardInput {
                wVk: VK_LWIN,
                wScan: 0,
                dwFlags: 0,
                time: 0,
                dwExtraInfo: 0,
            },
        },
        Input {
            r#type: INPUT_KEYBOARD,
            ki: KeyboardInput {
                wVk: VK_F11,
                wScan: 0,
                dwFlags: KEYEVENTF_EXTENDEDKEY,
                time: 0,
                dwExtraInfo: 0,
            },
        },
        Input {
            r#type: INPUT_KEYBOARD,
            ki: KeyboardInput {
                wVk: VK_F11,
                wScan: 0,
                dwFlags: KEYEVENTF_KEYUP | KEYEVENTF_EXTENDEDKEY,
                time: 0,
                dwExtraInfo: 0,
            },
        },
        Input {
            r#type: INPUT_KEYBOARD,
            ki: KeyboardInput {
                wVk: VK_LWIN,
                wScan: 0,
                dwFlags: KEYEVENTF_KEYUP,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    ];
    
    let size = std::mem::size_of::<Input>() as i32;
    let sent = unsafe { SendInput(4, inputs.as_ptr(), size) };
    
    if sent != 4 {
        Err(format!("SendInput failed: only {} of 4 inputs sent", sent))
    } else {
        Ok(())
    }
}

/// Encontra janela por nome (busca parcial)
pub fn find_window(name: &str) -> Hwnd {
    // Tentar busca exata primeiro
    let wide: Vec<u16> = OsStr::new(name).encode_wide().chain(std::iter::once(0)).collect();
    let hwnd = unsafe { FindWindowW(std::ptr::null(), wide.as_ptr()) };
    if !hwnd.is_null() {
        return hwnd;
    }
    
    // Busca parcial via EnumWindows
    // TODO: Implementar callback para EnumWindows
    // Por enquanto, retornar null se não encontrado
    std::ptr::null_mut()
}

/// Traz janela para frente (com AllowSetForegroundWindow)
pub fn bring_to_front(hwnd: Hwnd) {
    if hwnd.is_null() {
        return;
    }
    
    unsafe {
        // Permitir que qualquer processo traga janelas para frente
        AllowSetForegroundWindow(ASFW_ANY);
        
        // Restaurar janela se minimizada
        ShowWindow(hwnd, SW_RESTORE);
        
        // Trazer para frente
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
        SetFocus(hwnd);
    }
}

/// Fecha processo por nome
pub fn kill_process(name: &str) -> Result<(), String> {
    let output = std::process::Command::new("taskkill")
        .args(&["/IM", name, "/F"])
        .output()
        .map_err(|e| e.to_string())?;
    
    if output.status.success() {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

/// Ativa Xbox Mode via SendInput (Win+F11)
pub fn activate_xbox_mode() -> Result<(), String> {
    // Permitir que qualquer processo traga janelas para frente
    unsafe { AllowSetForegroundWindow(ASFW_ANY); }
    
    // Enviar Win+F11
    send_win_f11()?;
    
    // Aguardar Xbox app abrir
    thread::sleep(Duration::from_millis(2000));
    
    // Fechar processo do Xbox app
    let _ = kill_process("XboxApp.exe");
    let _ = kill_process("Xbox.exe");
    let _ = kill_process("XboxPcApp.exe");
    
    // Recuperar foco para XSTL (com retry)
    for _ in 0..5 {
        let hwnd = find_window("XSTL");
        if !hwnd.is_null() {
            bring_to_front(hwnd);
            break;
        }
        thread::sleep(Duration::from_millis(500));
    }
    
    Ok(())
}

/// Desativa Xbox Mode via SendInput (Win+F11)
pub fn deactivate_xbox_mode() -> Result<(), String> {
    send_win_f11()
}