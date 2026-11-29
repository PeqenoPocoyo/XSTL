//! PSO Cache — Cache de Pipeline State Objects em disco
//!
//! Evita recompilar PSOs já compilados em runs anteriores.
//! Cada PSO é identificado por um hash (shader hash + config + device).
//! Cache em: %LOCALAPPDATA%\xstl\<title>\pso_cache\

use std::fs;
use std::path::{Path, PathBuf};
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;

/// Entrada do cache de PSO
#[derive(Debug, Clone)]
pub struct PsoCacheEntry {
    /// Hash do PSO (identificador único)
    pub hash: u64,
    /// Caminho do arquivo no cache
    pub cache_path: PathBuf,
    /// Tamanho do blob (bytes)
    pub blob_size: u64,
    /// Timestamp de criação
    pub created_at: u64,
}

/// Gerenciador de cache de PSOs
pub struct PsoCache {
    /// Diretório do cache
    cache_dir: PathBuf,
    /// Estatísticas
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
}

impl PsoCache {
    pub fn new(cache_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&cache_dir);
        Self {
            cache_dir,
            hits: 0,
            misses: 0,
            evictions: 0,
        }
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
        let path = self.cache_path(hash);
        path.exists()
    }
    
    /// Carrega um PSO do cache
    pub fn load(&mut self, hash: u64) -> Option<Vec<u8>> {
        let path = self.cache_path(hash);
        if path.exists() {
            if let Ok(data) = fs::read(&path) {
                self.hits += 1;
                // Atualizar timestamp de acesso (touch)
                let _ = touch_file(&path);
                return Some(data);
            }
        }
        self.misses += 1;
        None
    }
    
    /// Salva um PSO no cache
    pub fn save(&self, hash: u64, blob: &[u8]) -> Result<(), String> {
        let path = self.cache_path(hash);
        
        // Criar diretório se necessário
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        
        fs::write(&path, blob).map_err(|e| e.to_string())?;
        Ok(())
    }
    
    /// Caminho do arquivo no cache (sharded por primeiros 2 hex chars)
    fn cache_path(&self, hash: u64) -> PathBuf {
        let hex = format!("{:016x}", hash);
        self.cache_dir.join(&hex[0..2]).join(format!("{}.pso", hex))
    }
    
    /// Limpa cache antigo (mantém apenas os N mais recentes)
    pub fn cleanup(&mut self, max_entries: usize) {
    // Default: 4GB cache (~80000 PSOs at ~50KB each)
        let mut entries: Vec<(PathBuf, u64)> = Vec::new();
        
        // Coletar todos os arquivos .pso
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
        
        // Se exceder o limite, remover os mais antigos
        if entries.len() > max_entries {
            entries.sort_by_key(|e| e.1);
            let to_remove = entries.len() - max_entries;
            for (path, _) in entries.iter().take(to_remove) {
                let _ = fs::remove_file(path);
                self.evictions += 1;
            }
        }
    }
    
    /// Estatísticas do cache
    pub fn stats(&self) -> (u64, u64, u64, usize) {
        let entries = self.count_entries();
        (self.hits, self.misses, self.evictions, entries)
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
}

/// Atualiza timestamp de acesso
fn touch_file(path: &Path) -> Result<(), String> {
    let now = std::time::SystemTime::now();
    let file = fs::OpenOptions::new().write(true).open(path).map_err(|e| e.to_string())?;
    file.set_modified(now).map_err(|e| e.to_string())?;
    Ok(())
}

/// Verifica se o cache está habilitado
pub fn cache_enabled() -> bool {
    std::env::var("XSTL_PSO_CACHE")
        .map(|v| v == "1" || v == "true")
        .unwrap_or(true)  // Default: enabled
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