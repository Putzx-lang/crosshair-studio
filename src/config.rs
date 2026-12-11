//! Penyimpanan pengaturan ke disk (JSON di folder config user).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    pub svg: String,
    pub size: f32,
    pub opacity: f32,
    pub offset: [f32; 2],
    pub show_overlay: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            svg: crate::templates::TEMPLATES[0].svg.to_owned(),
            size: 120.0,
            opacity: 1.0,
            offset: [0.0, 0.0],
            show_overlay: true,
        }
    }
}

impl Config {
    pub fn load() -> Self {
        Self::path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str::<Self>(&text).ok())
            .map(Self::sanitized)
            .unwrap_or_default()
    }

    pub fn exists() -> bool {
        Self::path().map(|path| path.exists()).unwrap_or(false)
    }

    /// Pastikan nilai dari disk selalu masuk akal, walau file diedit manual.
    fn sanitized(mut self) -> Self {
        if self.svg.trim().is_empty() || self.svg.len() > 1_000_000 {
            self.svg = Self::default().svg;
        }
        self.size = self.size.clamp(32.0, 320.0);
        self.opacity = self.opacity.clamp(0.05, 1.0);
        self.offset[0] = self.offset[0].clamp(-10_000.0, 10_000.0);
        self.offset[1] = self.offset[1].clamp(-10_000.0, 10_000.0);
        self
    }

    pub fn save(&self) -> std::io::Result<()> {
        let path = Self::path().ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "folder konfigurasi tidak ditemukan",
            )
        })?;

        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }

        let text = serde_json::to_string_pretty(self)
            .map_err(|err| std::io::Error::new(std::io::ErrorKind::Other, err))?;

        // Tulis ke file sementara lalu ganti, supaya config lama tidak rusak
        // kalau proses berhenti di tengah penulisan.
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, &text)?;
        if std::fs::rename(&tmp, &path).is_err() {
            std::fs::write(&path, &text)?;
            let _ = std::fs::remove_file(&tmp);
        }
        Ok(())
    }

    fn path() -> Option<PathBuf> {
        directories::BaseDirs::new()
            .map(|base| base.config_dir().join("CrosshairStudio").join("config.json"))
    }
}
