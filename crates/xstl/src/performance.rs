//! Performance — Throttling de memória e batch processing para pré-compilação
//!
//! Evita que a pré-compilação de pipelines trave o PC.

use std::time::Duration;
use std::thread;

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
            compile_threads: num_cpus(),
            max_ram_percent: 80,
            batch_size: 100,
            batch_delay_ms: 500,
            psa_cache: true,
            cpu_throttle_percent: 0,
        }
    }
}

/// Retorna número de CPUs (cores)
fn num_cpus() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(8)  // Limitar a 8 para evitar travar
}

/// Verifica uso de RAM atual (percentual)
pub fn ram_usage_percent() -> u32 {
    // TODO: Implementar via GetMemoryInfo (Windows) ou /proc/meminfo (Linux)
    // Por enquanto, retorna 0 (sem limite)
    0
}

/// Verifica se deve pausar (RAM > max_percent)
pub fn should_pause(max_percent: u32) -> bool {
    if max_percent == 0 {
        return false;
    }
    ram_usage_percent() > max_percent
}

/// Pausa até que a RAM esteja abaixo do limite
pub fn wait_for_ram(max_percent: u32) {
    while should_pause(max_percent) {
        thread::sleep(Duration::from_millis(1000));
    }
}

/// Processa um batch de itens com throttling
pub fn process_batch<T, F>(
    items: &[T],
    batch_size: usize,
    batch_delay_ms: u64,
    max_ram_percent: u32,
    mut process_fn: F,
) where
    F: FnMut(&T),
{
    let mut processed = 0;
    for item in items {
        // Verificar RAM antes de processar
        if max_ram_percent > 0 {
            wait_for_ram(max_ram_percent);
        }
        
        process_fn(item);
        processed += 1;
        
        // Pausa entre batches
        if processed % batch_size == 0 && processed < items.len() {
            thread::sleep(Duration::from_millis(batch_delay_ms));
        }
    }
}

/// Throttle de CPU (sleep proporcional)
pub fn cpu_throttle(throttle_percent: u32) {
    if throttle_percent > 0 && throttle_percent < 100 {
        let sleep_ms = (throttle_percent as u64 * 10) / 100;
        thread::sleep(Duration::from_millis(sleep_ms));
    }
}