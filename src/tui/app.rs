//! Root `NyScopeApp` state, props, messages, scan/filter helpers, and modal launchers.

use crate::config::{ConfigStore, NyScopeConfig, SortBy};
use crate::metrics::{DeepFileDetails, inspect_file_deep};
use crate::scanner::{
    AnalyzerService, FileFinding, ScanData, ScanRequest, Severity, sort_findings,
};
use crate::tui::config_form::ConfigEditorFields;
use crate::tui::filter::matches_live_filter;
use crate::tui::first_run::FirstRunChoice;
use crate::tui::state::{NyScopeRoute, SharedTuiStatus, ThemeMode};
use nyrui::prelude::*;
use std::path::{Path, PathBuf};

/// Props initializing the root [`NyScopeApp`] component.
#[derive(Clone, Debug)]
pub struct NyScopeAppProps {
    /// Project root directory to scan.
    pub root: PathBuf,
    /// Loaded layered configuration (global + project + explicit).
    pub loaded_config: LoadedConfig<NyScopeConfig>,
    /// Shared status bridge synced with [`crate::tui::NyScopeTuiDriver`].
    pub status: SharedTuiStatus,
}

impl Props for NyScopeAppProps {
    fn props_eq(&self, other: &Self) -> bool {
        self.root == other.root && self.loaded_config.value == other.loaded_config.value
    }
}

/// Internal messages dispatched to [`NyScopeApp`].
#[derive(Clone, Debug)]
pub enum NyScopeMsg {
    /// Switch to a specific workspace route.
    Navigate(NyScopeRoute),
    /// Cycle to the next workspace tab (`Tab`).
    NextTab,
    /// Open and focus the live `/` filter bar.
    StartFilter,
    /// Update the live filter text.
    SetFilterQuery(String),
    /// Leave the filter input while keeping filter active (`Enter`).
    CommitFilter,
    /// Clear active filter, return to Files, or request quit modal (`Esc`).
    ClearOrQuit,
    /// Cycle sort column (`s`).
    CycleSort,
    /// Reverse sort direction (`S`).
    ReverseSort,
    /// Toggle only-exceeded filter (`o`).
    ToggleOnlyExceeded,
    /// Track selected index in the filtered files table.
    SelectFileIndex(usize),
    /// Activate (open in editor) the file at `index` in the filtered table.
    ActivateFileIndex(usize),
    /// Open currently selected file in `$VISUAL`/`$EDITOR`.
    OpenSelectedInEditor,
    /// Copy selected file path to clipboard (`c`).
    CopySelectedPath,
    /// Copy compact AI-ready digest of current view to clipboard (`y`).
    CopyAiDigest,
    /// Jump from Hotspots tree to Files filtered by directory prefix.
    FilterByDirectory(SharedStr),
    /// Jump from Languages table to Files filtered by language.
    FilterByLanguageIndex(usize),
    /// Rescan project from disk (`r`).
    Rescan,
    /// Validate & save `.nyscope.toml` from Config editor fields (`Ctrl+S`).
    SaveConfig,
    /// Toggle Nyverune / Light theme and persist globally (`Ctrl+T`).
    ToggleTheme,
    /// Open fuzzy [`CommandPalette`] (`Ctrl+P`).
    OpenPalette,
    /// Execute a command selected in the [`CommandPalette`].
    ExecutePaletteCommand(SharedStr),
    /// Apply user choice from the first-run setup modal.
    FirstRunAction(FirstRunChoice),
    /// Open `?` Help modal.
    OpenHelp,
    /// Close Help modal.
    CloseHelp,
    /// Open `q` Quit confirmation modal.
    OpenQuitModal,
    /// Cancel Quit confirmation modal.
    CancelQuit,
    /// Confirm Quit (`Ctrl+Q` or modal confirm).
    Quit,
}

/// Root reactive TUI component for **NyScope**.
pub struct NyScopeApp {
    pub(crate) root_dir: PathBuf,
    pub(crate) loaded_config: LoadedConfig<NyScopeConfig>,
    pub(crate) theme_mode: ThemeMode,
    pub(crate) router: Router<NyScopeRoute>,
    pub(crate) status: SharedTuiStatus,
    pub(crate) scan_data: ScanData,
    pub(crate) filtered_files: Vec<FileFinding>,
    pub(crate) selected_idx: usize,
    pub(crate) cached_deep_path: Option<String>,
    pub(crate) cached_deep_details: Option<DeepFileDetails>,
    pub(crate) sort: SortBy,
    pub(crate) ascending: bool,
    pub(crate) only_exceeded: bool,
    pub(crate) filter_open: bool,
    pub(crate) filter_query: String,
    pub(crate) config_fields: ConfigEditorFields,
    pub(crate) config_error: Option<String>,
    pub(crate) status_message: String,
    pub(crate) palette_overlay: Option<OverlayId>,
    pub(crate) first_run_overlay: Option<OverlayId>,
    pub(crate) help_overlay: Option<OverlayId>,
    pub(crate) quit_overlay: Option<OverlayId>,
}

impl NyScopeApp {
    pub(crate) fn run_scan(&mut self, ctx: &ComponentContext<Self>) {
        let req = ScanRequest {
            root: self.root_dir.clone(),
            config: self.loaded_config.value.clone(),
            sort: self.sort,
            ascending: self.ascending,
            only_exceeded: false,
            limit: None,
            changed_ref: None,
            staged_only: false,
        };
        let res = if let Some(svc) = ctx
            .app_context()
            .and_then(|a| a.service::<AnalyzerService>().cloned())
        {
            svc.scan(&req)
        } else {
            AnalyzerService::new().scan(&req)
        };

        match res {
            Ok(data) => {
                self.scan_data = data;
                self.rebuild_filtered_files();
                self.status_message = format!(
                    "Scanned {} files ({} crit, {} warn)",
                    self.scan_data.summary.files_scanned,
                    self.scan_data.summary.files_crit,
                    self.scan_data.summary.files_warn,
                );
            }
            Err(err) => {
                self.status_message = format!("Scan error: {err}");
            }
        }
    }

    pub(crate) fn rebuild_filtered_files(&mut self) {
        let prev_path = self.selected_finding().map(|f| f.path.clone());
        let mut list: Vec<FileFinding> = self
            .scan_data
            .files
            .iter()
            .filter(|f| !self.only_exceeded || f.severity != Severity::Ok)
            .filter(|f| matches_live_filter(f, &self.filter_query))
            .cloned()
            .collect();
        sort_findings(&mut list, self.sort, self.ascending);
        self.filtered_files = list;

        if let Some(prev) = prev_path
            && let Some(pos) = self.filtered_files.iter().position(|f| f.path == prev)
        {
            self.selected_idx = pos;
        } else if self.filtered_files.is_empty() {
            self.selected_idx = 0;
        } else {
            self.selected_idx = self.selected_idx.min(self.filtered_files.len() - 1);
        }

        self.refresh_selected_deep_details();
    }

    pub(crate) fn selected_finding(&self) -> Option<&FileFinding> {
        self.filtered_files.get(self.selected_idx)
    }

    pub(crate) fn refresh_selected_deep_details(&mut self) {
        let Some(selected) = self.selected_finding() else {
            self.cached_deep_path = None;
            self.cached_deep_details = None;
            return;
        };
        if self.cached_deep_path.as_deref() == Some(selected.path.as_str()) {
            return;
        }
        let full_path = Path::new(&self.scan_data.root).join(&selected.path);
        self.cached_deep_path = Some(selected.path.clone());
        self.cached_deep_details = inspect_file_deep(&full_path).ok();
    }

    pub(crate) fn set_clipboard(
        &self,
        ctx: &ComponentContext<Self>,
        text: &str,
    ) -> Result<(), String> {
        if let Some(cb) = ctx
            .app_context()
            .and_then(|a| a.service::<Clipboard>().cloned())
        {
            cb.set_text(text)
        } else {
            crate::tui::clipboard::default_clipboard().set_text(text)
        }
    }

    pub(crate) fn project_config_target(&self) -> PathBuf {
        self.loaded_config
            .project_path
            .clone()
            .unwrap_or_else(|| self.root_dir.join(".nyscope.toml"))
    }

    pub(crate) fn global_config_path(&self, ctx: &RenderContext<Self>) -> PathBuf {
        ctx.app_context()
            .and_then(|a| a.service::<ConfigStore>().cloned())
            .map_or_else(
                || ConfigLoader::new("nyscope").default_global_path(),
                |store| store.global_config_path(),
            )
    }

    pub(crate) fn apply_directory_filter(&mut self, dir: &str) {
        self.filter_query = if dir == "." {
            String::new()
        } else {
            format!("{dir}/")
        };
        self.filter_open = false;
        self.status.set_filter_open(false);
        let _ = self.router.replace(NyScopeRoute::Files);
        self.status.set_route(NyScopeRoute::Files);
        self.rebuild_filtered_files();
        self.status_message = format!("Filtered by directory: {dir}");
    }

    pub(crate) fn apply_language_filter(&mut self, idx: usize) {
        if let Some((lang_id, lang_name)) = self
            .scan_data
            .languages
            .get(idx)
            .map(|l| (l.language_id.clone(), l.language.clone()))
        {
            self.filter_query = format!("lang:{lang_id}");
            self.filter_open = false;
            self.status.set_filter_open(false);
            let _ = self.router.replace(NyScopeRoute::Files);
            self.status.set_route(NyScopeRoute::Files);
            self.rebuild_filtered_files();
            self.status_message = format!("Filtered by language: {lang_name}");
        }
    }
}
