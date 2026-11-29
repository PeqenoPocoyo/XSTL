//! CPU Detection — Detecção de CPU para autoconfiguração
//!
//! Detecta modelo, cores, threads e geração via WMI/CIM.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub name: String,
    pub manufacturer: String,
    pub cores: u32,
    pub threads: u32,
    pub max_clock_mhz: u32,
    pub generation: String,
    pub is_xeon: bool,
    pub is_ryzen: bool,
    pub is_intel_core: bool,
}

impl CpuInfo {
    /// Detecta CPU via PowerShell CIM
    pub fn detect() -> Self {
        let mut info = Self {
            name: "Unknown CPU".to_string(),
            manufacturer: "Unknown".to_string(),
            cores: 4,
            threads: 8,
            max_clock_mhz: 0,
            generation: "Unknown".to_string(),
            is_xeon: false,
            is_ryzen: false,
            is_intel_core: false,
        };
        
        // Get CPU name
        if let Ok(out) = std::process::Command::new("powershell")
            .args(&["-NoProfile", "-Command", "Get-CimInstance Win32_Processor | Select-Object -First 1 Name, NumberOfCores, NumberOfLogicalProcessors, MaxClockSpeed, Manufacturer | ConvertTo-Json -Compress"])
            .output()
        {
            let json = String::from_utf8_lossy(&out.stdout);
            
            if let Some(name) = extract_json_str(&json, "Name") {
                info.name = name.clone();
                let lower = name.to_lowercase();
                info.is_xeon = lower.contains("xeon");
                info.is_ryzen = lower.contains("ryzen");
                info.is_intel_core = lower.contains("core") && (lower.contains("i3") || lower.contains("i5") || lower.contains("i7") || lower.contains("i9"));
                
                // Detect generation
                if info.is_ryzen {
                    if lower.contains("ryzen 9") { info.generation = "Ryzen 9".to_string(); }
                    else if lower.contains("ryzen 7") { info.generation = "Ryzen 7".to_string(); }
                    else if lower.contains("ryzen 5") { info.generation = "Ryzen 5".to_string(); }
                    else if lower.contains("ryzen 3") { info.generation = "Ryzen 3".to_string(); }
                    else { info.generation = "Ryzen".to_string(); }
                } else if info.is_intel_core {
                    // Try to extract generation number (i5-13400 -> 13th gen)
                    if let Some(gen) = extract_intel_gen(&name) {
                        info.generation = format!("{}th Gen Intel Core", gen);
                    } else {
                        info.generation = "Intel Core".to_string();
                    }
                } else if info.is_xeon {
                    info.generation = "Xeon".to_string();
                }
            }
            
            if let Some(cores) = extract_json_u32(&json, "NumberOfCores") {
                info.cores = cores;
            }
            if let Some(threads) = extract_json_u32(&json, "NumberOfLogicalProcessors") {
                info.threads = threads;
            }
            if let Some(clock) = extract_json_u32(&json, "MaxClockSpeed") {
                info.max_clock_mhz = clock;
            }
            if let Some(mfr) = extract_json_str(&json, "Manufacturer") {
                info.manufacturer = mfr;
            }
        }
        
        info
    }
    
    /// Auto-configura compile_threads baseado na CPU
    pub fn auto_compile_threads(&self) -> u32 {
        // Limitar a 4 para não sobrecarregar
        let threads = self.threads.min(8);
        // Para CPUs com poucos cores, usar metade
        if self.cores <= 4 {
            (self.cores / 2).max(1)
        } else {
            (threads / 2).max(2).min(4)
        }
    }
    
    /// Retorna nome curto para exibição
    pub fn short_name(&self) -> String {
        // Limpar nome (remover "AMD", "Intel", etc. se necessário)
        self.name.clone()
    }
    
    /// Retorna string de exibição para UI
    pub fn display(&self) -> String {
        format!("{} ({} cores / {} threads, {} MHz)", 
            self.name, self.cores, self.threads, self.max_clock_mhz)
    }
}

fn extract_json_str(json: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\":\"", key);
    let start = json.find(&pat)? + pat.len();
    let end = json[start..].find('"')? + start;
    Some(json[start..end].to_string())
}

fn extract_json_u32(json: &str, key: &str) -> Option<u32> {
    let pat = format!("\"{}\":", key);
    let start = json.find(&pat)? + pat.len();
    let rest = &json[start..];
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

fn extract_intel_gen(name: &str) -> Option<u32> {
    // i5-13400 -> 13, i7-12700K -> 12, i9-14900K -> 14
    let lower = name.to_lowercase();
    for prefix in ["i3-", "i5-", "i7-", "i9-"] {
        if let Some(idx) = lower.find(prefix) {
            let after = &lower[idx + prefix.len()..];
            // Extract first 2 digits
            let digits: String = after.chars().take_while(|c| c.is_ascii_digit()).collect();
            if digits.len() >= 2 {
                if let Ok(gen) = digits[..2].parse::<u32>() {
                    return Some(gen);
                }
            }
        }
    }
    None
}