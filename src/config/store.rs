//! Layered TOML loading and persistence store powered by [`nyrui::prelude::ConfigLoader`].

use crate::config::template::{
    render_project_config_toml, render_starter_global_toml, render_starter_project_toml,
};
use crate::config::types::NyScopeConfig;
use nyrui::prelude::{
    AppError, ConfigError, ConfigLoader, LoadedConfig, ValidationErrors, merge_toml_values,
};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

/// Environment variable overriding or layering an explicit config file path.
pub const ENV_CONFIG_PATH: &str = "NYSCOPE_CONFIG";

/// Loads layered configuration for `start_dir` (global `~/.config/nyscope/config.toml` +
/// nearest `.nyscope.toml`/`nyscope.toml` + optional explicit path or `$NYSCOPE_CONFIG`).
pub fn load_layered_config(
    start_dir: Option<&Path>,
    explicit_path: Option<&Path>,
    global_dir_override: Option<&Path>,
) -> Result<LoadedConfig<NyScopeConfig>, AppError> {
    let mut loader = ConfigLoader::new("nyscope").env_var(ENV_CONFIG_PATH);
    if let Some(dir) = start_dir {
        loader = loader.start_dir(dir);
    }
    if let Some(path) = explicit_path {
        loader = loader.explicit_path(path);
    }
    if let Some(gdir) = global_dir_override {
        loader = loader.global_dir(gdir);
    }
    let loaded = loader.load::<NyScopeConfig>().map_err(|err| match err {
        ConfigError::Io { path, source } => {
            if source.kind() == std::io::ErrorKind::NotFound {
                AppError::not_found(format!("config file not found at `{}`", path.display()))
            } else {
                AppError::external(format!("failed to read `{}`: {source}", path.display()))
            }
        }
        ConfigError::Parse { path, source } => {
            let mut errs = ValidationErrors::new();
            errs.add(
                "config",
                format!("invalid TOML in `{}`: {source}", path.display()),
            );
            AppError::validation(errs)
        }
        ConfigError::Deserialize { source } => {
            let mut errs = ValidationErrors::new();
            errs.add("config", format!("invalid config schema: {source}"));
            AppError::validation(errs)
        }
    })?;
    loaded.value.validate().map_err(AppError::validation)?;
    Ok(loaded)
}

/// Thread-safe configuration store registered in [`nyrui::prelude::AppContext`].
#[derive(Clone, Debug)]
pub struct ConfigStore {
    inner: Arc<RwLock<LoadedConfig<NyScopeConfig>>>,
    global_dir_override: Option<PathBuf>,
}

impl ConfigStore {
    /// Creates a [`ConfigStore`] initialized with `loaded`.
    #[must_use]
    pub fn new(loaded: LoadedConfig<NyScopeConfig>) -> Self {
        Self {
            inner: Arc::new(RwLock::new(loaded)),
            global_dir_override: None,
        }
    }

    /// Creates a [`ConfigStore`] with an explicit global config directory override (for tests).
    #[must_use]
    pub fn with_global_dir(
        loaded: LoadedConfig<NyScopeConfig>,
        global_dir: impl Into<PathBuf>,
    ) -> Self {
        Self {
            inner: Arc::new(RwLock::new(loaded)),
            global_dir_override: Some(global_dir.into()),
        }
    }

    /// Returns a cloned snapshot of the current [`LoadedConfig<NyScopeConfig>`].
    pub fn snapshot(&self) -> Result<LoadedConfig<NyScopeConfig>, AppError> {
        self.inner
            .read()
            .map(|g| g.clone())
            .map_err(|_| AppError::external("config store lock poisoned"))
    }

    /// Reloads layered config for `start_dir` (and optional `explicit_path`).
    pub fn load_for(
        &self,
        start_dir: Option<&Path>,
        explicit_path: Option<&Path>,
    ) -> Result<LoadedConfig<NyScopeConfig>, AppError> {
        load_layered_config(
            start_dir,
            explicit_path,
            self.global_dir_override.as_deref(),
        )
    }

    /// Returns the path where global `~/.config/nyscope/config.toml` should be saved.
    #[must_use]
    pub fn global_config_path(&self) -> PathBuf {
        let mut loader = ConfigLoader::new("nyscope");
        if let Some(dir) = &self.global_dir_override {
            loader = loader.global_dir(dir);
        }
        loader.default_global_path()
    }

    /// Persists `[appearance].theme` to global `config.toml` without clobbering other settings.
    pub fn save_theme_preference(&self, theme_name: &str) -> Result<(), AppError> {
        let path = self.global_config_path();
        let mut doc = if path.is_file() {
            let content = fs::read_to_string(&path).unwrap_or_default();
            toml::from_str::<toml::Value>(&content)
                .unwrap_or_else(|_| toml::Value::Table(toml::map::Map::new()))
        } else {
            toml::Value::Table(toml::map::Map::new())
        };

        let mut overlay_appearance = toml::map::Map::new();
        overlay_appearance.insert(
            String::from("theme"),
            toml::Value::String(theme_name.to_string()),
        );
        let mut overlay_root = toml::map::Map::new();
        overlay_root.insert(
            String::from("appearance"),
            toml::Value::Table(overlay_appearance),
        );
        merge_toml_values(&mut doc, toml::Value::Table(overlay_root));

        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| {
                AppError::external(format!(
                    "failed to create config directory `{}`: {err}",
                    parent.display()
                ))
            })?;
        }
        let serialized = toml::to_string_pretty(&doc)
            .map_err(|err| AppError::external(format!("failed to serialize config: {err}")))?;
        fs::write(&path, serialized).map_err(|err| {
            AppError::external(format!("failed to write `{}`: {err}", path.display()))
        })?;

        if let Ok(mut guard) = self.inner.write() {
            guard.value.appearance.theme = theme_name.to_string();
        }
        Ok(())
    }

    /// Saves updated thresholds & filters to a project `.nyscope.toml` file.
    pub fn save_project_config(
        &self,
        target_path: &Path,
        cfg: &NyScopeConfig,
    ) -> Result<(), AppError> {
        cfg.validate().map_err(AppError::validation)?;
        let content = render_project_config_toml(cfg);
        if let Some(parent) = target_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| {
                AppError::external(format!(
                    "failed to create directory `{}`: {err}",
                    parent.display()
                ))
            })?;
        }
        fs::write(target_path, content).map_err(|err| {
            AppError::external(format!(
                "failed to write `{}`: {err}",
                target_path.display()
            ))
        })?;
        if let Ok(mut guard) = self.inner.write() {
            guard.value = cfg.clone();
            guard.project_path = Some(target_path.to_path_buf());
        }
        Ok(())
    }

    /// Creates a starter global `config.toml` at [`Self::global_config_path`].
    pub fn init_global_config(
        &self,
        cfg: &NyScopeConfig,
        force: bool,
    ) -> Result<(PathBuf, bool), AppError> {
        let target = self.global_config_path();
        let existed = target.exists();
        if existed && !force {
            return Err(AppError::conflict(format!(
                "`{}` already exists (pass --force to overwrite)",
                target.display()
            )));
        }
        if let Some(parent) = target.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|err| {
                AppError::external(format!(
                    "failed to create directory `{}`: {err}",
                    parent.display()
                ))
            })?;
        }
        fs::write(&target, render_starter_global_toml(cfg)).map_err(|err| {
            AppError::external(format!("failed to write `{}`: {err}", target.display()))
        })?;
        if let Ok(mut guard) = self.inner.write() {
            guard.global_path = Some(target.clone());
        }
        Ok((target, existed))
    }

    /// Creates a starter project `.nyscope.toml` inside `project_root`.
    pub fn init_project_config(
        &self,
        project_root: &Path,
        cfg: &NyScopeConfig,
        force: bool,
    ) -> Result<(PathBuf, bool), AppError> {
        let target = project_root.join(".nyscope.toml");
        let existed = target.exists();
        if existed && !force {
            return Err(AppError::conflict(format!(
                "`{}` already exists (pass --force to overwrite)",
                target.display()
            )));
        }
        fs::write(&target, render_starter_project_toml(project_root, cfg)).map_err(|err| {
            AppError::external(format!("failed to write `{}`: {err}", target.display()))
        })?;
        if let Ok(mut guard) = self.inner.write() {
            guard.project_path = Some(target.clone());
        }
        Ok((target, existed))
    }
}
