//! Performance — Throttling real de RAM e batch processing
//!
//! Limita o uso de RAM durante a pré-compilação de pipelines.
//! Usa GlobalMemoryStatusEx (Windows) para medir RAM em tempo real.

use std::thread;
use std::time::Duration;

/// Configuração de performance (carregada do xstl.toml)
#[derive(Debug, Clone)]
pub struct PerformanceSettings {
    pub compile_threads: usize,
    pub max_ram_percent: u32,
    pub batch_size: usize,
    pub batch_delay_ms: u64,
    pub psa_cache: bool,
    pub cpu_throttle_percent: u32,
}

impl Default for PerformanceSettings {
    fn default() -> Self {
        Self {
            compile_threads: 4,
            max_ram_percent: 75,
            batch_size: 50,
            batch_delay_ms: 500,
            psa_cache: true,
            cpu_throttle_percent: 0,
        }
    }
}

impl PerformanceSettings {
    /// Carrega do env vars (XSTL_*)
    pub fn from_env() -> Self {
        let mut s = Self::default();
        
        if let Ok(v) = std::env::var("XSTL_COMPILE_THREADS") {
            if let Ok(n) = v.parse::<usize>() {
                s.compile_threads = n.min(16);
            }
        }
        if let Ok(v) = std::env::var("XSTL_MAX_RAM_PERCENT") {
            if let Ok(n) = v.parse::<u32>() {
                s.max_ram_percent = n.clamp(10, 100);
            }
        }
        if let Ok(v) = std::env::var("XSTL_BATCH_SIZE") {
            if let Ok(n) = v.parse::<usize>() {
                s.batch_size = n.max(1);
            }
        }
        if let Ok(v) = std::env::var("XSTL_BATCH_DELAY_MS") {
            if let Ok(n) = v.parse::<u64>() {
                s.batch_delay_ms = n;
            }
        }
        if let Ok(v) = std::env::var("XSTL_CPU_THROTTLE") {
            if let Ok(n) = v.parse::<u32>() {
                s.cpu_throttle_percent = n.clamp(0, 90);
            }
        }
        
        s
    }
}

// ===== Windows Memory API =====

#[repr(C)]
struct MemoryStatusEx {
    dwLength: u32,
    dwMemoryLoad: u32,        // Percentual de uso de RAM (0-100)
    ullTotalPhys: u64,        // RAM total (bytes)
    ullAvailPhys: u64,        // RAM disponível (bytes)
    ullTotalPageFile: u64,
    ullAvailPageFile: u64,
    ullTotalVirtual: u64,
    ullAvailVirtual: u64,
    ullAvailExtendedVirtual: u64,
}

extern "system" {
    fn GlobalMemoryStatusEx(lpBuffer: *mut MemoryStatusEx) -> i32;
}

/// Informações de memória do sistema
#[derive(Debug, Clone, Copy)]
pub struct MemoryInfo {
    /// Percentual de uso (0-100)
    pub load_percent: u32,
    /// RAM total (MiB)
    pub total_mib: u64,
    /// RAM disponível (MiB)
    pub avail_mib: u64,
    /// RAM usada (MiB)
    pub used_mib: u64,
}

/// Lê o uso de memória do sistema (Windows GlobalMemoryStatusEx)
pub fn memory_info() -> MemoryInfo {
    let mut status = MemoryStatusEx {
        dwLength: std::mem::size_of::<MemoryStatusEx>() as u32,
        dwMemoryLoad: 0,
        ullTotalPhys: 0,
        ullAvailPhys: 0,
        ullTotalPageFile: 0,
        ullAvailPageFile: 0,
        ullTotalVirtual: 0,
        ullAvailVirtual: 0,
        ullAvailExtendedVirtual: 0,
    };
    
    unsafe {
        GlobalMemoryStatusEx(&mut status);
    }
    
    MemoryInfo {
        load_percent: status.dwMemoryLoad,
        total_mib: status.ullTotalPhys / (1024 * 1024),
        avail_mib: status.ullAvailPhys / (1024 * 1024),
        used_mib: (status.ullTotalPhys - status.ullAvailPhys) / (1024 * 1024),
    }
}

/// Percentual de uso de RAM atual
pub fn ram_usage_percent() -> u32 {
    memory_info().load_percent
}

/// RAM disponível em MiB
pub fn ram_available_mib() -> u64 {
    memory_info().avail_mib
}

/// Verifica se deve pausar (RAM > max_percent)
pub fn should_pause(max_percent: u32) -> bool {
    if max_percent == 0 || max_percent >= 100 {
        return false;
    }
    ram_usage_percent() >= max_percent
}

/// Pausa até que a RAM esteja abaixo do limite (com timeout)
pub fn wait_for_ram(max_percent: u32, max_wait_secs: u64) {
    let deadline = std::time::Instant::now() + Duration::from_secs(max_wait_secs);
    while should_pause(max_percent) {
        if std::time::Instant::now() > deadline {
            break;  // Timeout — prosseguir mesmo assim
        }
        thread::sleep(Duration::from_millis(2000));
    }
}

/// Processa itens em batches com throttling de RAM
/// Retorna o índice do próximo item a processar (para streaming)
pub fn process_batched<T>(
    items: &[T],
    settings: &PerformanceSettings,
    mut process_fn: impl FnMut(&T),
) {
    let batch_size = settings.batch_size.max(1);
    let mut processed = 0;
    
    for item in items {
        // Throttle de RAM: pausar se RAM > max_percent (timeout 60s)
        if settings.max_ram_percent > 0 {
            wait_for_ram(settings.max_ram_percent, 60);
        }
        
        // Throttle de CPU
        if settings.cpu_throttle_percent > 0 {
            let sleep_ms = (settings.cpu_throttle_percent as u64 * 10) / 100;
            thread::sleep(Duration::from_millis(sleep_ms));
        }
        
        process_fn(item);
        processed += 1;
        
        // Pausa entre batches
        if processed % batch_size == 0 && processed < items.len() {
            thread::sleep(Duration::from_millis(settings.batch_delay_ms));
        }
    }
}

/// Log de status de memória (para debug)
pub fn log_memory_status(context: &str) -> String {
    let info = memory_info();
    format!(
        "[{} RAM: {}/{} MiB used ({}%)]",
        context, info.used_mib, info.total_mib, info.load_percent
    )
}

/// Throttle de CPU (sleep proporcional)
pub fn cpu_throttle(throttle_percent: u32) {
    if throttle_percent > 0 && throttle_percent < 100 {
        let sleep_ms = (throttle_percent as u64 * 10) / 100;
        thread::sleep(Duration::from_millis(sleep_ms));
    }
}