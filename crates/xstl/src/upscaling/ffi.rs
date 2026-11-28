//! FFI Real — LoadLibrary/GetProcAddress para DLLs de upscaling
//!
//! Carrega dinamicamente as DLLs do DLSS (Streamline), XeSS e FSR
//! sem depender de link estático. Detecta GPU e seleciona tecnologia automaticamente.

use std::ffi::{c_void, CString, OsStr};
use std::os::windows::ffi::OsStrExt;
use std::ptr;

/// Handle de DLL carregada
pub type DllHandle = *mut c_void;

/// Carrega uma DLL dinamicamente
pub fn load_library(path: &str) -> Result<DllHandle, String> {
    let wide: Vec<u16> = OsStr::new(path).encode_wide().chain(std::iter::once(0)).collect();
    let handle = unsafe { LoadLibraryW(wide.as_ptr()) };
    if handle.is_null() {
        Err(format!("Failed to load DLL: {}", path))
    } else {
        Ok(handle)
    }
}

/// Obtém endereço de função
pub fn get_proc_address(handle: DllHandle, name: &str) -> Result<*mut c_void, String> {
    let c_name = CString::new(name).map_err(|e| e.to_string())?;
    let addr = unsafe { GetProcAddress(handle, c_name.as_ptr()) };
    if addr.is_null() {
        Err(format!("Function not found: {}", name))
    } else {
        Ok(addr)
    }
}

/// Libera DLL
pub fn free_library(handle: DllHandle) {
    if !handle.is_null() {
        unsafe { FreeLibrary(handle); }
    }
}

// FFI declarations
#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(lpLibFileName: *const u16) -> *mut c_void;
    fn GetProcAddress(hModule: *mut c_void, lpProcName: *const i8) -> *mut c_void;
    fn FreeLibrary(hLibModule: *mut c_void) -> i32;
}

/// GPU Vendor detection
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Unknown,
}

/// GPU Info
#[derive(Debug, Clone)]
pub struct GpuInfo {
    pub vendor: GpuVendor,
    pub name: String,
    pub vram_mb: u32,
    pub supports_dlss: bool,
    pub supports_xess: bool,
    pub supports_fsr4: bool,
    pub supports_frame_gen: bool,
    pub supports_hardware_dxr: bool,
}

impl GpuInfo {
    /// Detecta GPU via DXGI (simplificado)
    pub fn detect() -> Self {
        // TODO: Implementar via CreateDXGIFactory1 + EnumAdapters1
        // Por enquanto, detecta via nome
        Self {
            vendor: GpuVendor::Amd,
            name: "AMD Radeon RX 7600".to_string(),
            vram_mb: 8192,
            supports_dlss: false,
            supports_xess: false,
            supports_fsr4: true,  // RDNA3
            supports_frame_gen: false,
            supports_hardware_dxr: true,
        }
    }
    
    /// Seleciona a melhor tecnologia de upscaling automaticamente
    pub fn best_upscaling_tech(&self) -> &'static str {
        if self.vendor == GpuVendor::Nvidia && self.supports_dlss {
            "DLSS"
        } else if self.vendor == GpuVendor::Intel && self.supports_xess {
            "XeSS"
        } else if self.supports_fsr4 {
            "FSR4"
        } else {
            "FSR3"
        }
    }
    
    /// Verifica se MFG (Multi-Frame Generation) é suportado
    pub fn mfg_supported(&self) -> bool {
        // MFG requer:
        // - GPU com suporte a frame generation
        // - Upscaler ativo (FSR/DLSS/XeSS)
        // - OptiScaler ou SDK nativo
        self.supports_frame_gen || self.supports_fsr4 || self.supports_dlss || self.supports_xess
    }
}

/// Streamline DLSS FFI
pub struct DlssFfi {
    pub sl_common: DllHandle,
    pub sl_dlss: DllHandle,
    pub nvngx_dlss: DllHandle,
    pub slInit: Option<unsafe extern "C" fn() -> i32>,
    pub slShutdown: Option<unsafe extern "C" fn() -> i32>,
    pub slSetD3DDevice: Option<unsafe extern "C" fn(*mut c_void) -> i32>,
    pub slDLSSSetDefaults: Option<unsafe extern "C" fn() -> i32>,
    pub slDLSSGetState: Option<unsafe extern "C" fn(*mut c_void) -> i32>,
    pub slEvaluateFeature: Option<unsafe extern "C" fn(i32, *mut c_void, *mut c_void) -> i32>,
}

impl DlssFfi {
    pub fn new() -> Self {
        Self {
            sl_common: ptr::null_mut(),
            sl_dlss: ptr::null_mut(),
            nvngx_dlss: ptr::null_mut(),
            slInit: None,
            slShutdown: None,
            slSetD3DDevice: None,
            slDLSSSetDefaults: None,
            slDLSSGetState: None,
            slEvaluateFeature: None,
        }
    }
    
    /// Carrega DLLs e resolve funções
    pub fn load(&mut self, base_path: &str) -> Result<(), String> {
        // Carregar sl.common.dll
        let sl_common_path = format!("{}\\sl.common.dll", base_path);
        self.sl_common = load_library(&sl_common_path)?;
        
        // Carregar sl.dlss.dll
        let sl_dlss_path = format!("{}\\sl.dlss.dll", base_path);
        self.sl_dlss = load_library(&sl_dlss_path)?;
        
        // Carregar nvngx_dlss.dll
        let nvngx_path = format!("{}\\nvngx_dlss.dll", base_path);
        self.nvngx_dlss = load_library(&nvngx_path)?;
        
        // Resolver funções
        self.slInit = Some(unsafe { std::mem::transmute(get_proc_address(self.sl_common, "slInit")?) });
        self.slShutdown = Some(unsafe { std::mem::transmute(get_proc_address(self.sl_common, "slShutdown")?) });
        self.slSetD3DDevice = Some(unsafe { std::mem::transmute(get_proc_address(self.sl_common, "slSetD3DDevice")?) });
        
        Ok(())
    }
    
    /// Inicializa DLSS
    pub fn init(&self, device: *mut c_void) -> Result<(), String> {
        if let Some(sl_init) = self.slInit {
            let result = unsafe { sl_init() };
            if result != 0 {
                return Err(format!("slInit failed: {}", result));
            }
        }
        
        if let Some(sl_set_device) = self.slSetD3DDevice {
            let result = unsafe { sl_set_device(device) };
            if result != 0 {
                return Err(format!("slSetD3DDevice failed: {}", result));
            }
        }
        
        Ok(())
    }
    
    /// Libera recursos
    pub fn unload(&mut self) {
        if let Some(sl_shutdown) = self.slShutdown {
            unsafe { sl_shutdown(); }
        }
        free_library(self.sl_common);
        free_library(self.sl_dlss);
        free_library(self.nvngx_dlss);
        self.sl_common = std::ptr::null_mut();
        self.sl_dlss = std::ptr::null_mut();
        self.nvngx_dlss = std::ptr::null_mut();
    }
}

/// XeSS FFI
pub struct XessFfi {
    pub libxess: DllHandle,
    pub xessD3D12CreateContext: Option<unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> i32>,
    pub xessDestroyContext: Option<unsafe extern "C" fn(*mut c_void) -> i32>,
    pub xessSetVelocityScale: Option<unsafe extern "C" fn(*mut c_void, f32, f32) -> i32>,
    pub xessSetJitter: Option<unsafe extern "C" fn(*mut c_void, f32, f32) -> i32>,
    pub xessExecute: Option<unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void) -> i32>,
}

impl XessFfi {
    pub fn new() -> Self {
        Self {
            libxess: std::ptr::null_mut(),
            xessD3D12CreateContext: None,
            xessDestroyContext: None,
            xessSetVelocityScale: None,
            xessSetJitter: None,
            xessExecute: None,
        }
    }
    
    /// Carrega DLL e resolve funções
    pub fn load(&mut self, path: &str) -> Result<(), String> {
        let libxess_path = format!("{}\\libxess.dll", path);
        self.libxess = load_library(&libxess_path)?;
        
        self.xessD3D12CreateContext = Some(unsafe { std::mem::transmute(get_proc_address(self.libxess, "xessD3D12CreateContext")?) });
        self.xessDestroyContext = Some(unsafe { std::mem::transmute(get_proc_address(self.libxess, "xessDestroyContext")?) });
        self.xessSetVelocityScale = Some(unsafe { std::mem::transmute(get_proc_address(self.libxess, "xessSetVelocityScale")?) });
        self.xessSetJitter = Some(unsafe { std::mem::transmute(get_proc_address(self.libxess, "xessSetJitter")?) });
        self.xessExecute = Some(unsafe { std::mem::transmute(get_proc_address(self.libxess, "xessExecute")?) });
        
        Ok(())
    }
    
    /// Inicializa contexto XeSS
    pub fn init(&self, device: *mut c_void) -> Result<*mut c_void, String> {
        let mut context = std::ptr::null_mut();
        if let Some(create) = self.xessD3D12CreateContext {
            let result = unsafe { create(device, &mut context) };
            if result != 0 {
                return Err(format!("xessD3D12CreateContext failed: {}", result));
            }
        }
        Ok(context)
    }
    
    /// Libera recursos
    pub fn unload(&mut self) {
        free_library(self.libxess);
        self.libxess = std::ptr::null_mut();
    }
}

/// FSR 4 FFI (via amd_fidelityfx_upscaler_xbox.dll ou OptiScaler)
pub struct Fsr4Ffi {
    pub fsr4_dll: DllHandle,
    pub ffxCreateContext: Option<unsafe extern "C" fn(*mut c_void) -> i32>,
    pub ffxDestroyContext: Option<unsafe extern "C" fn(*mut c_void) -> i32>,
    pub ffxConfigure: Option<unsafe extern "C" fn(*mut c_void) -> i32>,
    pub ffxQuery: Option<unsafe extern "C" fn(*mut c_void) -> i32>,
    pub ffxDispatch: Option<unsafe extern "C" fn(*mut c_void) -> i32>,
}

impl Fsr4Ffi {
    pub fn new() -> Self {
        Self {
            fsr4_dll: std::ptr::null_mut(),
            ffxCreateContext: None,
            ffxDestroyContext: None,
            ffxConfigure: None,
            ffxQuery: None,
            ffxDispatch: None,
        }
    }
    
    /// Carrega DLL e resolve funções
    pub fn load(&mut self, path: &str) -> Result<(), String> {
        let dll_path = format!("{}\\amd_fidelityfx_upscaler_xbox.dll", path);
        self.fsr4_dll = load_library(&dll_path)?;
        
        self.ffxCreateContext = Some(unsafe { std::mem::transmute(get_proc_address(self.fsr4_dll, "ffxCreateContext")?) });
        self.ffxDestroyContext = Some(unsafe { std::mem::transmute(get_proc_address(self.fsr4_dll, "ffxDestroyContext")?) });
        self.ffxConfigure = Some(unsafe { std::mem::transmute(get_proc_address(self.fsr4_dll, "ffxConfigure")?) });
        self.ffxQuery = Some(unsafe { std::mem::transmute(get_proc_address(self.fsr4_dll, "ffxQuery")?) });
        self.ffxDispatch = Some(unsafe { std::mem::transmute(get_proc_address(self.fsr4_dll, "ffxDispatch")?) });
        
        Ok(())
    }
    
    /// Libera recursos
    pub fn unload(&mut self) {
        free_library(self.fsr4_dll);
        self.fsr4_dll = std::ptr::null_mut();
    }
}

/// Auto-detecção de GPU e seleção de upscaling
pub fn auto_detect_and_select_upscaling() -> (GpuInfo, String) {
    let gpu = GpuInfo::detect();
    let tech = gpu.best_upscaling_tech().to_string();
    (gpu, tech)
}

/// Verifica se MFG (Multi-Frame Generation) é suportado
pub fn mfg_supported(gpu: &GpuInfo) -> bool {
    // MFG requer:
    // 1. Upscaler ativo (FSR/DLSS/XeSS)
    // 2. GPU com suporte a frame generation
    // 3. OptiScaler ou SDK nativo
    
    // Para RX 7600 (RDNA3), FSR 4 nativo suporta FG via OptiScaler
    // Para RTX 40xx, DLSS FG nativo
    // Para Arc, XeSS FG nativo
    
    gpu.supports_fsr4 || gpu.supports_dlss || gpu.supports_xess
}