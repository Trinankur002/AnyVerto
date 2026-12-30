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
    Obsidian,
    #[default]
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

/// Named reusable conversion preset persisted locally in `settings.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConversionPreset {
    pub name: String,
    #[serde(default)]
    pub target_format: Option<FileFormat>,
    #[serde(default)]
    pub options: ConversionOptions,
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
    #[serde(default)]
    pub presets: Vec<ConversionPreset>,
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
            presets: Vec::new(),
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

/// Isolated settings/history/session directory for Portable builds so Portable and
/// Installed editions coexist safely without overwriting each other's state.
/// Logs still live under `data_dir()/logs` so nothing accumulates beside the executable.
pub fn portable_data_dir() -> PathBuf {
    data_dir().join("portable")
}

pub fn data_dir_for_portable(is_portable: bool) -> PathBuf {
    if is_portable {
        portable_data_dir()
    } else {
        data_dir()
    }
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
    pub recovery_notices: Vec<String>,
}

fn load_json_with_recovery<T: serde::de::DeserializeOwned>(
    path: &std::path::Path,
    label: &str,
    notices: &mut Vec<String>,
) -> Option<T> {
    let raw = fs::read_to_string(path).ok()?;
    let trimmed = raw.trim_start_matches('\u{feff}');
    match serde_json::from_str::<T>(trimmed) {
        Ok(val) => Some(val),
        Err(err) => {
            let backup = path.with_file_name(format!(
                "{}.corrupt",
                path.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| label.to_string())
            ));
            let _ = fs::copy(path, &backup);
            let msg = format!(
                "Recovered {label} after a read error ({err}); backed up to {}.",
                backup.display()
            );
            crate::logging::log_warn("store", &msg);
            notices.push(msg);
            None
        }
    }
}

impl LocalStore {
    pub fn load_default() -> Self {
        Self::load_from(data_dir())
    }

    /// Loads settings/history from the appropriate edition directory.
    /// For Portable builds, seeds `portable/settings.json` once from the legacy shared
    /// `data_dir()/settings.json` if present (read-only copy; never deletes the original).
    pub fn load_for_edition(is_portable: bool) -> Self {
        let dir = data_dir_for_portable(is_portable);
        if is_portable {
            let legacy_settings = data_dir().join("settings.json");
            let portable_settings = dir.join("settings.json");
            if !portable_settings.exists() && legacy_settings.exists() {
                let _ = fs::create_dir_all(&dir);
                let _ = fs::copy(&legacy_settings, &portable_settings);
            }
        }
        Self::load_from(dir)
    }

    pub fn root_dir(&self) -> Option<&std::path::Path> {
        self.root.as_deref()
    }

    pub fn load_from(root: PathBuf) -> Self {
        let history_path = root.join("history.json");
        let settings_path = root.join("settings.json");
        let mut recovery_notices = Vec::new();

        let history = load_json_with_recovery(&history_path, "history.json", &mut recovery_notices)
            .unwrap_or_default();

        let settings =
            load_json_with_recovery(&settings_path, "settings.json", &mut recovery_notices)
                .unwrap_or_default();

        Self {
            root: Some(root),
            history,
            settings,
            recovery_notices,
        }
    }

    /// Inserts a history record in memory without writing to disk (call `save_history` once per batch).
    pub fn push_history_deferred(&mut self, record: HistoryRecord) {
        self.history.insert(0, record);
        if self.history.len() > MAX_HISTORY_ENTRIES {
            self.history.truncate(MAX_HISTORY_ENTRIES);
        }
    }

    pub fn record_history(&mut self, record: HistoryRecord) {
        self.push_history_deferred(record);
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

    pub fn load_session(&mut self) -> Vec<SessionQueueItem> {
        let Some(root) = &self.root else {
            return Vec::new();
        };
        let path = root.join("session.json");
        load_json_with_recovery(&path, "session.json", &mut self.recovery_notices)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_bom_prefixed_session_and_backs_up_corrupt_json() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("settings.json"), b"{not valid json").unwrap();
        fs::write(dir.path().join("session.json"), "\u{feff}[]".as_bytes()).unwrap();

        let mut store = LocalStore::load_from(dir.path().to_path_buf());
        assert_eq!(store.settings.theme_preset, ThemePreset::NativeWindows);
        assert!(dir.path().join("settings.json.corrupt").exists());
        assert_eq!(store.recovery_notices.len(), 1);

        let items = store.load_session();
        assert!(items.is_empty());
        assert_eq!(store.recovery_notices.len(), 1);
    }

    #[test]
    fn deferred_history_batches_disk_writes_and_backs_up_corrupt_history() {
        let dir = tempfile::tempdir().unwrap();
        let hist_path = dir.path().join("history.json");
        fs::write(&hist_path, b"corrupt!").unwrap();

        let mut store = LocalStore::load_from(dir.path().to_path_buf());
        assert!(dir.path().join("history.json.corrupt").exists());
        assert_eq!(store.recovery_notices.len(), 1);

        // Remove original so we can prove deferred push doesn't write disk yet
        fs::remove_file(&hist_path).unwrap();
        store.push_history_deferred(HistoryRecord {
            timestamp: "2026-12-29 18:00:00".to_string(),
            source_path: "a.png".to_string(),
            output_path: Some("a.jpg".to_string()),
            target_format: "JPEG".to_string(),
            status: JobStatus::Succeeded,
            output_size_bytes: Some(123),
            error_message: None,
            options_summary: None,
        });
        assert!(!hist_path.exists());
        store.save_history().unwrap();
        assert!(hist_path.exists());
        let reloaded = LocalStore::load_from(dir.path().to_path_buf());
        assert_eq!(reloaded.history.len(), 1);
    }

    #[test]
    fn theme_preset_default_matches_settings_default() {
        assert_eq!(
            ThemePreset::default(),
            PersistedSettings::default().theme_preset
        );
    }

    #[test]
    fn portable_data_dir_is_isolated_from_installed_data_dir() {
        assert_ne!(data_dir_for_portable(true), data_dir_for_portable(false));
        assert_eq!(data_dir_for_portable(true), portable_data_dir());
        assert_eq!(data_dir_for_portable(false), data_dir());
        assert!(portable_data_dir().starts_with(data_dir()));
    }

    #[test]
    fn settings_presets_round_trip_and_preserve_legacy_json() {
        let dir = tempfile::tempdir().unwrap();
        // Legacy JSON without `presets` field loads cleanly
        fs::write(
            dir.path().join("settings.json"),
            r#"{"output_dir":null,"collision":"auto_rename","quality":90,"max_width":1920,"concurrency":4}"#,
        )
        .unwrap();
        let mut store = LocalStore::load_from(dir.path().to_path_buf());
        assert!(store.settings.presets.is_empty());

        store.settings.presets.push(ConversionPreset {
            name: "Web JPEG 80%".to_string(),
            target_format: Some(FileFormat::Jpeg),
            options: ConversionOptions {
                quality: Some(80),
                width: Some(1280),
                strip_metadata: true,
                ..Default::default()
            },
        });
        store.save_settings().unwrap();
        let reloaded = LocalStore::load_from(dir.path().to_path_buf());
        assert_eq!(reloaded.settings.presets.len(), 1);
        assert_eq!(reloaded.settings.presets[0].name, "Web JPEG 80%");
        assert_eq!(
            reloaded.settings.presets[0].target_format,
            Some(FileFormat::Jpeg)
        );
    }
}
