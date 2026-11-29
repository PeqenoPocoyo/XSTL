//! PSO Cache — Cache de Pipeline State Objects em disco
//!
//! Evita recompilar PSOs já compilados em runs anteriores.
//! Cada PSO é identificado por um hash (shader hash + config + device).
//! Cache em: %LOCALAPPDATA%\xstl\<title>\pso_cache\
//!
//! Env vars:
//! - XSTL_PSO_CACHE=0 → desabilita cache
//! - XSTL_PSO_CACHE_SIZE_MB → tamanho máximo (default 4096 MB)
//! - XSTL_DATA_ROOT → diretório base

use std::fs;
use std::path::{Path, PathBuf};
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;
use std::time::SystemTime;

/// Entrada do cache de PSO
#[derive(Debug, Clone)]
pub struct PsoCacheEntry {
    pub hash: u64,
    pub cache_path: PathBuf,
    pub blob_size: u64,
    pub created_at: u64,
    pub last_accessed: u64,
}

/// Gerenciador de cache de PSOs
pub struct PsoCache {
    cache_dir: PathBuf,
    max_size_bytes: u64,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub saves: u64,
}

impl PsoCache {
    pub fn new(cache_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&cache_dir);
        
        let max_size_mb = std::env::var("XSTL_PSO_CACHE_SIZE_MB")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(4096);  // Default: 4GB
        
        Self {
            cache_dir,
            max_size_bytes: max_size_mb * 1024 * 1024,
            hits: 0,
            misses: 0,
            evictions: 0,
            saves: 0,
        }
    }
    
    /// Verifica se o cache está habilitado
    pub fn is_enabled() -> bool {
        std::env::var("XSTL_PSO_CACHE")
            .map(|v| v != "0" && v != "false" && v != "no")
            .unwrap_or(true)  // Default: enabled
    }
    
    /// Gera hash de um PSO (shader hash + config + device)
    pub fn compute_hash(shader_hash: u64, config_hash: u64, device_id: u64) -> u64 {
        let mut hasher = DefaultHasher::new();
        shader_hash.hash(&mut hasher);
        config_hash.hash(&mut hasher);
        device_id.hash(&mut hasher);
        hasher.finish()
    }
    
    /// Verifica se um PSO está no cache
    pub fn contains(&self, hash: u64) -> bool {
        self.cache_path(hash).exists()
    }
    
    /// Carrega um PSO do cache
    pub fn load(&mut self, hash: u64) -> Option<Vec<u8>> {
        let path = self.cache_path(hash);
        if path.exists() {
            if let Ok(data) = fs::read(&path) {
                self.hits += 1;
                let _ = touch_file(&path);
                return Some(data);
            }
        }
        self.misses += 1;
        None
    }
    
    /// Salva um PSO no cache
    pub fn save(&mut self, hash: u64, blob: &[u8]) -> Result<(), String> {
        // Verificar tamanho do cache antes de salvar
        self.cleanup_if_needed(blob.len() as u64);
        
        let path = self.cache_path(hash);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        
        fs::write(&path, blob).map_err(|e| e.to_string())?;
        self.saves += 1;
        Ok(())
    }
    
    /// Caminho do arquivo no cache (sharded por primeiros 2 hex chars)
    fn cache_path(&self, hash: u64) -> PathBuf {
        let hex = format!("{:016x}", hash);
        self.cache_dir.join(&hex[0..2]).join(format!("{}.pso", hex))
    }
    
    /// Limpa cache se necessário (LRU, remove mais antigos)
    fn cleanup_if_needed(&mut self, new_blob_size: u64) {
        let current_size = self.cache_size();
        if current_size + new_blob_size <= self.max_size_bytes {
            return;
        }
        
        // Coletar todos os arquivos .pso com timestamp
        let mut entries: Vec<(PathBuf, u64)> = Vec::new();
        if let Ok(dirs) = fs::read_dir(&self.cache_dir) {
            for dir in dirs.flatten() {
                if let Ok(files) = fs::read_dir(dir.path()) {
                    for file in files.flatten() {
                        if file.path().extension().map(|e| e == "pso").unwrap_or(false) {
                            if let Ok(meta) = file.metadata() {
                                if let Ok(modified) = meta.modified() {
                                    let ts = modified.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs();
                                    entries.push((file.path(), ts));
                                }
                            }
                        }
                    }
                }
            }
        }
        
        // Ordenar por timestamp (mais antigos primeiro)
        entries.sort_by_key(|e| e.1);
        
        // Remover até ter espaço
        let mut removed_size = 0u64;
        let target_free = new_blob_size + (self.max_size_bytes / 10);  // 10% de margem
        for (path, _) in &entries {
            if removed_size >= target_free {
                break;
            }
            if let Ok(meta) = fs::metadata(path) {
                removed_size += meta.len();
            }
            let _ = fs::remove_file(path);
            self.evictions += 1;
        }
    }
    
    /// Tamanho total do cache em bytes
    pub fn cache_size(&self) -> u64 {
        let mut total = 0u64;
        if let Ok(dirs) = fs::read_dir(&self.cache_dir) {
            for dir in dirs.flatten() {
                if let Ok(files) = fs::read_dir(dir.path()) {
                    for file in files.flatten() {
                        if let Ok(meta) = file.metadata() {
                            total += meta.len();
                        }
                    }
                }
            }
        }
        total
    }
    
    /// Estatísticas do cache
    pub fn stats(&self) -> (u64, u64, u64, u64, usize) {
        let entries = self.count_entries();
        (self.hits, self.misses, self.evictions, self.saves, entries)
    }
    
    /// Conta entradas no cache
    fn count_entries(&self) -> usize {
        let mut count = 0;
        if let Ok(dirs) = fs::read_dir(&self.cache_dir) {
            for dir in dirs.flatten() {
                if let Ok(files) = fs::read_dir(dir.path()) {
                    count += files.flatten().filter(|f| {
                        f.path().extension().map(|e| e == "pso").unwrap_or(false)
                    }).count();
                }
            }
        }
        count
    }
    
    /// Limpa todo o cache
    pub fn clear(&mut self) {
        let _ = fs::remove_dir_all(&self.cache_dir);
        let _ = fs::create_dir_all(&self.cache_dir);
        self.hits = 0;
        self.misses = 0;
        self.evictions = 0;
        self.saves = 0;
    }
}

/// Atualiza timestamp de acesso
fn touch_file(path: &Path) -> Result<(), String> {
    let now = SystemTime::now();
    let file = fs::OpenOptions::new().write(true).open(path).map_err(|e| e.to_string())?;
    file.set_modified(now).map_err(|e| e.to_string())?;
    Ok(())
}

/// Diretório do cache de PSOs
pub fn cache_dir(title: &str) -> PathBuf {
    let base = std::env::var("XSTL_DATA_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let home = std::env::var("USERPROFILE").unwrap_or_else(|_| "C:\\Users\\Default".to_string());
            PathBuf::from(home).join("AppData").join("Local").join("xstl").join(title)
        });
    base.join("pso_cache")
}