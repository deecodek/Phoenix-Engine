//! Phoenix Package Manager

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use thiserror::Error;

/// Package manager errors
#[derive(Error, Debug)]
pub enum PackageManagerError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    
    #[error("Package not found: {0}")]
    PackageNotFound(String),
    
    #[error("Invalid manifest: {0}")]
    InvalidManifest(String),
}

pub type Result<T> = std::result::Result<T, PackageManagerError>;

/// Package manifest (phoenix.toml)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub package: PackageInfo,
    #[serde(default)]
    pub dependencies: HashMap<String, String>,
    #[serde(default)]
    pub dev_dependencies: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageInfo {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default)]
    pub license: Option<String>,
}

/// Package manager
pub struct PackageManager {
    /// Project root directory
    project_root: PathBuf,
    /// Installed packages
    installed: HashMap<String, PackageInfo>,
}

impl PackageManager {
    pub fn new(project_root: &Path) -> Self {
        Self {
            project_root: project_root.to_path_buf(),
            installed: HashMap::new(),
        }
    }
    
    /// Load manifest from project root
    pub fn load_manifest(&self) -> Result<Manifest> {
        let manifest_path = self.project_root.join("phoenix.toml");
        let content = std::fs::read_to_string(manifest_path)?;
        let manifest: Manifest = toml::from_str(&content)
            .map_err(|e| PackageManagerError::InvalidManifest(e.to_string()))?;
        Ok(manifest)
    }
    
    /// Install a package
    pub fn install(&mut self, name: &str, version: &str) -> Result<()> {
        // For now, just record the installation
        // A full implementation would:
        // 1. Fetch from registry
        // 2. Download package
        // 3. Verify checksum
        // 4. Install to vendor directory
        
        self.installed.insert(
            name.to_string(),
            PackageInfo {
                name: name.to_string(),
                version: version.to_string(),
                description: String::new(),
                authors: Vec::new(),
                license: None,
            },
        );
        
        Ok(())
    }
    
    /// Uninstall a package
    pub fn uninstall(&mut self, name: &str) -> Result<()> {
        self.installed.remove(name);
        Ok(())
    }
    
    /// List installed packages
    pub fn list_installed(&self) -> Vec<&PackageInfo> {
        self.installed.values().collect()
    }
    
    /// Check if a package is installed
    pub fn is_installed(&self, name: &str) -> bool {
        self.installed.contains_key(name)
    }
    
    /// Update all packages
    pub fn update(&mut self) -> Result<Vec<(String, String, String)>> {
        // Returns list of (name, old_version, new_version)
        // For now, just return empty
        Ok(Vec::new())
    }
}

impl Default for PackageManager {
    fn default() -> Self {
        Self::new(Path::new("."))
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_package_manager() {
        let mut pm = PackageManager::new(Path::new("."));
        pm.install("test-package", "1.0.0").unwrap();
        
        assert!(pm.is_installed("test-package"));
        assert!(!pm.is_installed("other-package"));
    }
}
