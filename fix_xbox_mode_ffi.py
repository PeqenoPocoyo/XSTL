path = r'D:\XSTL\crates\xstl\src\ui\xbox_mode.rs'
with open(path, 'r') as f:
    content = f.read()

# Replace activate method
old_activate = '''    /// Ativa o Xbox Mode (simula Win+F11)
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
    }'''

new_activate = '''    /// Ativa o Xbox Mode (via SendInput Win+F11)
    pub fn activate(&self) -> Result<(), String> {
        if !self.fse_available {
            return Err("Xbox Mode not available".to_string());
        }
        
        // Enviar Win+F11 via FFI (user32.dll SendInput)
        crate::ui::xbox_mode_ffi::activate_xbox_mode()
    }'''

assert old_activate in content, "activate not found"
content = content.replace(old_activate, new_activate)

# Replace deactivate method
old_deactivate = '''    /// Desativa o Xbox Mode
    pub fn deactivate(&self) -> Result<(), String> {
        if !self.fse_available {
            return Err("Xbox Mode not available".to_string());
        }
        
        // Simular Win+F11 novamente
        let _ = Command::new("powershell")
            .args(&["-Command", "Add-Type -AssemblyName System.Windows.Forms; [System.Windows.Forms.SendKeys]::SendWait('^{F11}')"])
            .output();
        
        Ok(())
    }'''

new_deactivate = '''    /// Desativa o Xbox Mode (via SendInput Win+F11)
    pub fn deactivate(&self) -> Result<(), String> {
        if !self.fse_available {
            return Err("Xbox Mode not available".to_string());
        }
        
        crate::ui::xbox_mode_ffi::deactivate_xbox_mode()
    }'''

assert old_deactivate in content, "deactivate not found"
content = content.replace(old_deactivate, new_deactivate)

# Replace close_xbox_app method
old_close = '''    /// Fecha o processo do Xbox app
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
    }'''

new_close = '''    /// Fecha o processo do Xbox app (via taskkill)
    pub fn close_xbox_app(&self) {
        crate::ui::xbox_mode_ffi::kill_process("XboxApp.exe").ok();
        crate::ui::xbox_mode_ffi::kill_process("Xbox.exe").ok();
        crate::ui::xbox_mode_ffi::kill_process("XboxPcApp.exe").ok();
    }'''

assert old_close in content, "close not found"
content = content.replace(old_close, new_close)

# Replace focus_xstl method
old_focus = '''    /// Recupera foco para a janela do XSTL
    pub fn focus_xstl(&self) {
        // TODO: Usar SetForegroundWindow via FFI
        // Por enquanto, usar PowerShell
        let _ = Command::new("powershell")
            .args(&["-Command", "Add-Type -AssemblyName Microsoft.VisualBasic; [Microsoft.VisualBasic.Interaction]::AppActivate('XSTL')"])
            .output();
    }'''

new_focus = '''    /// Recupera foco para a janela do XSTL (via FFI)
    pub fn focus_xstl(&self) {
        let hwnd = crate::ui::xbox_mode_ffi::find_window("XSTL");
        if !hwnd.is_null() {
            crate::ui::xbox_mode_ffi::bring_to_front(hwnd);
        }
    }'''

assert old_focus in content, "focus not found"
content = content.replace(old_focus, new_focus)

with open(path, 'w') as f:
    f.write(content)
print('Done')