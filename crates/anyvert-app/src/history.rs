use anyvert_core::{
    AtomicStage, CollisionPolicy, ConversionOptions, FileFormat, JobStatus, Result,
};
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use std::env;
use std::fs;
use std::path::PathBuf;

const MAX_HISTORY_ENTRIES: usize = 500;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryRecord {
    pub timestamp: String,
    pub source_path: String,
    pub output_path: Option<String>,
    pub target_format: String,
    pub status: JobStatus,
    pub output_size_bytes: Option<u64>,
    pub error_message: Option<String>,
    #[serde(default)]
    pub options_summary: Option<String>,
}

/// Persisted per-file queue item state including independent conversion overrides.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionQueueItem {
    pub path: PathBuf,
    pub selected: bool,
    pub target_format: Option<FileFormat>,
    #[serde(default)]
    pub options: Option<ConversionOptions>,
}

/// Controls where converted output files are saved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OutputMode {
    /// Save next to each input file (default).
    #[default]
    SameAsSource,
    /// Save all outputs into the configured default folder.
    DefaultFolder,
    /// Prompt the user to choose a destination folder on every batch conversion.
    AskEveryTime,
}

impl OutputMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::SameAsSource => "Same folder as source",
            Self::DefaultFolder => "Default output folder",
            Self::AskEveryTime => "Ask every time",
        }
    }
}

/// Independent light/dark appearance polarity applied to every design language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppearanceMode {
    #[default]
    System,
    Light,
    Dark,
}

impl AppearanceMode {
    pub const ALL: &'static [Self] = &[Self::Light, Self::Dark, Self::System];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::System => "System",
        }
    }
}

/// Selectable visual theme / design language.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemePreset {
    #[default]
    Obsidian,
    NativeWindows,
    Material3You,
    AppleGlass,
    Minimalist,
}

impl ThemePreset {
    pub const ALL: &'static [Self] = &[
        Self::NativeWindows,
        Self::Obsidian,
        Self::Material3You,
        Self::AppleGlass,
        Self::Minimalist,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Obsidian => "Obsidian Dark",
            Self::NativeWindows => "Native Windows",
            Self::Material3You => "Material 3 You",
            Self::AppleGlass => "Apple Glass",
            Self::Minimalist => "Minimalist",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Obsidian => "Slate & restrained indigo",
            Self::NativeWindows => "Win11 Fluent & Mica",
            Self::Material3You => "Tonal surfaces & pills",
            Self::AppleGlass => "Frosted glass layers",
            Self::Minimalist => "Paper, ink & serif",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedSettings {
    pub output_dir: Option<PathBuf>,
    #[serde(default)]
    pub output_mode: OutputMode,
    pub collision: CollisionPolicy,
    pub quality: u8,
    pub max_width: Option<u32>,
    pub concurrency: usize,
    #[serde(default)]
    pub theme_preset: ThemePreset,
    #[serde(default)]
    pub appearance_mode: AppearanceMode,
    #[serde(default)]
    pub first_run_context_menu_prompted: bool,
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            output_dir: None,
            output_mode: OutputMode::SameAsSource,
            collision: CollisionPolicy::AutoRename,
            quality: 85,
            max_width: None,
            concurrency: default_concurrency(),
            theme_preset: ThemePreset::NativeWindows,
            appearance_mode: AppearanceMode::System,
            first_run_context_menu_prompted: false,
        }
    }
}

pub fn default_concurrency() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get().clamp(1, 4))
        .unwrap_or(2)
}

pub fn data_dir() -> PathBuf {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Anyvert")
}

pub fn now_timestamp_display() -> String {
    let ts = Timestamp::now();
    ts.to_zoned(jiff::tz::TimeZone::system())
        .strftime("%Y-%m-%d %H:%M:%S")
        .to_string()
}

/// Atomic local JSON store for settings and conversion history (pluggable for SQLite in Phase 5b).
#[derive(Debug, Clone, Default)]
pub struct LocalStore {
    root: Option<PathBuf>,
    pub history: Vec<HistoryRecord>,
    pub settings: PersistedSettings,
}

impl LocalStore {
    pub fn load_default() -> Self {
        Self::load_from(data_dir())
    }

    pub fn load_from(root: PathBuf) -> Self {
        let history_path = root.join("history.json");
        let settings_path = root.join("settings.json");

        let history = fs::read_to_string(&history_path)
            .ok()
            .and_then(|s| {
                serde_json::from_str::<Vec<HistoryRecord>>(s.trim_start_matches('\u{feff}')).ok()
            })
            .unwrap_or_default();

        let settings = fs::read_to_string(&settings_path)
            .ok()
            .and_then(|s| {
                serde_json::from_str::<PersistedSettings>(s.trim_start_matches('\u{feff}')).ok()
            })
            .unwrap_or_default();

        Self {
            root: Some(root),
            history,
            settings,
        }
    }

    pub fn record_history(&mut self, record: HistoryRecord) {
        self.history.insert(0, record);
        if self.history.len() > MAX_HISTORY_ENTRIES {
            self.history.truncate(MAX_HISTORY_ENTRIES);
        }
        let _ = self.save_history();
    }

    pub fn clear_history(&mut self) -> Result<()> {
        self.history.clear();
        self.save_history()
    }

    pub fn save_history(&self) -> Result<()> {
        let Some(root) = &self.root else {
            return Ok(());
        };
        let path = root.join("history.json");
        let json = serde_json::to_string_pretty(&self.history).unwrap_or_else(|_| "[]".to_string());
        let stage = AtomicStage::create(&path)?;
        fs::write(stage.temp_path(), json).map_err(|e| anyvert_core::AnyvertError::io(&path, e))?;
        stage.commit(true)?;
        Ok(())
    }

    pub fn save_settings(&self) -> Result<()> {
        let Some(root) = &self.root else {
            return Ok(());
        };
        let path = root.join("settings.json");
        let json =
            serde_json::to_string_pretty(&self.settings).unwrap_or_else(|_| "{}".to_string());
        let stage = AtomicStage::create(&path)?;
        fs::write(stage.temp_path(), json).map_err(|e| anyvert_core::AnyvertError::io(&path, e))?;
        stage.commit(true)?;
        Ok(())
    }

    pub fn load_session(&self) -> Vec<SessionQueueItem> {
        let Some(root) = &self.root else {
            return Vec::new();
        };
        let path = root.join("session.json");
        fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<SessionQueueItem>>(&s).ok())
            .unwrap_or_default()
    }

    pub fn save_session(&self, items: &[SessionQueueItem]) -> Result<()> {
        let Some(root) = &self.root else {
            return Ok(());
        };
        let path = root.join("session.json");
        let json = serde_json::to_string_pretty(items).unwrap_or_else(|_| "[]".to_string());
        let stage = AtomicStage::create(&path)?;
        fs::write(stage.temp_path(), json).map_err(|e| anyvert_core::AnyvertError::io(&path, e))?;
        stage.commit(true)?;
        Ok(())
    }
}
