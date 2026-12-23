use std::path::PathBuf;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub data_dir: PathBuf,
    pub config_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub window_width: i32,
    pub window_height: i32,
    pub maximized: bool,
    pub theme: String,
}

impl Default for Config {
    fn default() -> Self {
        let proj = ProjectDirs::from("com", "github", "ibook")
            .expect("Could not determine project directories");
        
        Self {
            data_dir: proj.data_dir().to_path_buf(),
            config_dir: proj.config_dir().to_path_buf(),
            cache_dir: proj.cache_dir().to_path_buf(),
            window_width: 1200,
            window_height: 750,
            maximized: false,
            theme: "default".to_string(),
        }
    }
}

impl Config {
    pub fn load() -> crate::error::Result<Self> {
        let proj = ProjectDirs::from("com", "github", "ibook")
            .expect("Could not determine project directories");
        
        let config_path = proj.config_dir().join("config.json");
        
        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            let mut config: Config = serde_json::from_str(&content)?;
            // Ensure directories exist
            config.data_dir = proj.data_dir().to_path_buf();
            config.config_dir = proj.config_dir().to_path_buf();
            config.cache_dir = proj.cache_dir().to_path_buf();
            Ok(config)
        } else {
            let config = Config::default();
            config.save()?;
            Ok(config)
        }
    }

    pub fn save(&self) -> crate::error::Result<()> {
        let proj = ProjectDirs::from("com", "github", "ibook")
            .expect("Could not determine project directories");
        
        std::fs::create_dir_all(proj.config_dir())?;
        let config_path = proj.config_dir().join("config.json");
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(config_path, content)?;
        Ok(())
    }
}
