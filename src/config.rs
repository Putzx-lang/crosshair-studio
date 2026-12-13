//! Penyimpanan pengaturan ke disk (JSON di folder config user).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

const LEGACY_CLASSIC_GREEN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64" fill="none">
  <g stroke="#000000" stroke-width="5" stroke-linecap="round" opacity="0.85">
    <path d="M32 6 V25 M32 39 V58 M6 32 H25 M39 32 H58"/>
  </g>
  <g stroke="#39ff14" stroke-width="2.4" stroke-linecap="round">
    <path d="M32 6 V25 M32 39 V58 M6 32 H25 M39 32 H58"/>
  </g>
  <circle cx="32" cy="32" r="2" fill="#39ff14"/>
</svg>"##;

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Profile {
    pub name: String,
    pub svg: String,
    pub size: f32,
    pub opacity: f32,
    pub offset: [f32; 2],
}

impl Profile {
    fn sanitized(mut self) -> Self {
        self.name = self.name.trim().chars().take(24).collect();
        if self.name.is_empty() {
            self.name = "Profil".to_owned();
        }
        if self.svg == LEGACY_CLASSIC_GREEN {
            self.svg = crate::templates::TEMPLATES[0].svg.to_owned();
        }
        if self.svg.trim().is_empty() || self.svg.len() > 1_000_000 {
            self.svg = crate::templates::TEMPLATES[0].svg.to_owned();
        }
        self.size = self.size.clamp(32.0, 320.0);
        self.opacity = self.opacity.clamp(0.05, 1.0);
        self.offset[0] = self.offset[0].clamp(-10_000.0, 10_000.0);
        self.offset[1] = self.offset[1].clamp(-10_000.0, 10_000.0);
        self
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Config {
    pub svg: String,
    pub size: f32,
    pub opacity: f32,
    pub offset: [f32; 2],
    pub show_overlay: bool,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default)]
    pub profiles: Vec<Profile>,
    #[serde(default)]
    pub active_profile: usize,
    #[serde(default)]
    pub monitor: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            svg: crate::templates::TEMPLATES[0].svg.to_owned(),
            size: 120.0,
            opacity: 1.0,
            offset: [0.0, 0.0],
            show_overlay: true,
            theme: ThemeMode::Dark,
            profiles: vec![Profile {
                name: "Profil 1".to_owned(),
                svg: crate::templates::TEMPLATES[0].svg.to_owned(),
                size: 120.0,
                opacity: 1.0,
                offset: [0.0, 0.0],
            }],
            active_profile: 0,
            monitor: 0,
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
        if self.svg == LEGACY_CLASSIC_GREEN {
            self.svg = crate::templates::TEMPLATES[0].svg.to_owned();
        }
        if self.svg.trim().is_empty() || self.svg.len() > 1_000_000 {
            self.svg = Self::default().svg;
        }
        self.size = self.size.clamp(32.0, 320.0);
        self.opacity = self.opacity.clamp(0.05, 1.0);
        self.offset[0] = self.offset[0].clamp(-10_000.0, 10_000.0);
        self.offset[1] = self.offset[1].clamp(-10_000.0, 10_000.0);
        self.profiles = self
            .profiles
            .into_iter()
            .take(20)
            .map(Profile::sanitized)
            .collect();
        if self.profiles.is_empty() {
            self.profiles.push(Profile {
                name: "Profil 1".to_owned(),
                svg: self.svg.clone(),
                size: self.size,
                opacity: self.opacity,
                offset: self.offset,
            });
        }
        self.active_profile = self.active_profile.min(self.profiles.len() - 1);
        self.monitor = self.monitor.min(15);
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

    pub fn path() -> Option<PathBuf> {
        directories::BaseDirs::new().map(|base| {
            base.config_dir()
                .join("CrosshairStudio")
                .join("config.json")
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_config_defaults_to_dark_theme() {
        let value = serde_json::json!({
            "svg": crate::templates::TEMPLATES[0].svg,
            "size": 120.0,
            "opacity": 1.0,
            "offset": [0.0, 0.0],
            "show_overlay": true
        });

        let config: Config = serde_json::from_value(value).unwrap();
        assert_eq!(config.theme, ThemeMode::Dark);
    }

    #[test]
    fn light_theme_is_persisted() {
        let mut config = Config::default();
        config.theme = ThemeMode::Light;

        let serialized = serde_json::to_string(&config).unwrap();
        let restored: Config = serde_json::from_str(&serialized).unwrap();

        assert_eq!(restored.theme, ThemeMode::Light);
    }

    #[test]
    fn old_classic_template_migrates_without_its_outline() {
        let mut config = Config::default();
        config.svg = LEGACY_CLASSIC_GREEN.to_owned();

        assert_eq!(config.sanitized().svg, crate::templates::TEMPLATES[0].svg);
    }

    #[test]
    fn config_without_profiles_gains_one_profile() {
        let value = serde_json::json!({
            "svg": crate::templates::TEMPLATES[2].svg,
            "size": 88.0,
            "opacity": 0.5,
            "offset": [12.0, -4.0],
            "show_overlay": true
        });

        let config: Config = serde_json::from_value(value).unwrap();
        assert!(config.profiles.is_empty());

        let config = config.sanitized();
        assert_eq!(config.profiles.len(), 1);
        assert_eq!(config.profiles[0].svg, crate::templates::TEMPLATES[2].svg);
        assert_eq!(config.profiles[0].size, 88.0);
        assert_eq!(config.profiles[0].offset, [12.0, -4.0]);
        assert_eq!(config.active_profile, 0);
    }

    #[test]
    fn profile_values_are_clamped() {
        let mut config = Config::default();
        config.profiles = vec![Profile {
            name: "   ".to_owned(),
            svg: String::new(),
            size: 900.0,
            opacity: 0.0,
            offset: [99_999.0, -99_999.0],
        }];

        let config = config.sanitized();
        let profile = &config.profiles[0];
        assert_eq!(profile.name, "Profil");
        assert_eq!(profile.svg, crate::templates::TEMPLATES[0].svg);
        assert_eq!(profile.size, 320.0);
        assert_eq!(profile.opacity, 0.05);
        assert_eq!(profile.offset, [10_000.0, -10_000.0]);
    }

    #[test]
    fn active_profile_and_monitor_are_clamped() {
        let mut config = Config::default();
        config.active_profile = 99;
        config.monitor = 99;

        let config = config.sanitized();
        assert_eq!(config.active_profile, 0);
        assert_eq!(config.monitor, 15);
    }
}
