//! Modal & CommandPalette overlay launchers and action helpers for [`NyScopeApp`].

use crate::config::ConfigStore;
use crate::report::format_ai_scan_digest;
use crate::scanner::ScanData;
use crate::tui::app::{NyScopeApp, NyScopeMsg};
use crate::tui::config_form::ConfigEditorFields;
use crate::tui::first_run::{FirstRunChoice, FirstRunModal, FirstRunModalProps};
use crate::tui::modals::{HelpModal, HelpModalProps, QuitConfirmModal, QuitConfirmModalProps};
use crate::tui::state::NyScopeRoute;
use nyrui::prelude::*;

impl NyScopeApp {
    pub(crate) fn open_palette(&mut self, ctx: &mut ComponentContext<Self>) {
        if let Some(prev) = self.palette_overlay.take() {
            ctx.overlays().close(prev);
        }
        let on_exec = ctx.callback(NyScopeMsg::ExecutePaletteCommand);
        let mut reg = CommandRegistry::new();
        reg.register(CommandEntry::new("view.files", "View: Files & Inspector").shortcut("1"));
        reg.register(CommandEntry::new("view.hotspots", "View: Directory Hotspots").shortcut("2"));
        reg.register(CommandEntry::new("view.languages", "View: Language Breakdown").shortcut("3"));
        reg.register(CommandEntry::new("view.config", "View: Config & Thresholds").shortcut("4"));
        reg.register(CommandEntry::new("action.rescan", "Rescan Project from Disk").shortcut("r"));
        reg.register(
            CommandEntry::new("action.toggle_over", "Toggle Exceeded Files Only").shortcut("o"),
        );
        reg.register(CommandEntry::new("action.cycle_sort", "Cycle Sort Metric").shortcut("s"));
        reg.register(CommandEntry::new("action.copy_ai", "Copy Compact AI Digest").shortcut("y"));
        reg.register(
            CommandEntry::new("action.copy_path", "Copy Selected File Path").shortcut("c"),
        );
        reg.register(
            CommandEntry::new("action.toggle_theme", "Toggle Nyverune / Light Theme")
                .shortcut("Ctrl+T"),
        );
        reg.register(CommandEntry::new("action.help", "Show Keyboard Shortcuts").shortcut("?"));
        reg.register(CommandEntry::new("action.quit", "Quit NyScope").shortcut("Ctrl+Q"));

        let palette = CommandPalette::from_registry(reg)
            .title("NyScope Command Palette")
            .placeholder("Type a command or view...")
            .on_execute(on_exec)
            .into_node();

        let id = ctx
            .overlays()
            .open_modal(CommandPalette::default_modal_config(), palette);
        self.palette_overlay = Some(id);
    }

    pub(crate) fn open_help(&mut self, ctx: &mut ComponentContext<Self>) {
        if let Some(prev) = self.help_overlay.take() {
            ctx.overlays().close(prev);
        }
        let on_close = ctx.callback(|()| NyScopeMsg::CloseHelp);
        let modal = UiNode::Component(ComponentDescriptor::of::<HelpModal>(
            HelpModalProps { on_close },
            NodeKey::Explicit(Key::from("nyscope-help-modal")),
        ));
        let cfg = ModalConfig::new()
            .trap_focus(true)
            .auto_focus(true)
            .close_on_escape(true)
            .backdrop(true)
            .clear_background(true)
            .width(Constraint::Length(78))
            .height(Constraint::Length(17))
            .alignment(Alignment::CENTER);
        let id = ctx.overlays().open_modal(cfg, modal);
        self.help_overlay = Some(id);
    }

    pub(crate) fn open_quit_modal(&mut self, ctx: &mut ComponentContext<Self>) {
        if let Some(prev) = self.quit_overlay.take() {
            ctx.overlays().close(prev);
        }
        let on_confirm = ctx.callback(|()| NyScopeMsg::Quit);
        let on_cancel = ctx.callback(|()| NyScopeMsg::CancelQuit);
        let modal = UiNode::Component(ComponentDescriptor::of::<QuitConfirmModal>(
            QuitConfirmModalProps {
                on_confirm,
                on_cancel,
            },
            NodeKey::Explicit(Key::from("nyscope-quit-modal")),
        ));
        let cfg = ModalConfig::new()
            .trap_focus(true)
            .auto_focus(true)
            .close_on_escape(true)
            .backdrop(true)
            .clear_background(true)
            .width(Constraint::Length(52))
            .height(Constraint::Length(7))
            .alignment(Alignment::CENTER);
        let id = ctx.overlays().open_modal(cfg, modal);
        self.quit_overlay = Some(id);
    }

    pub(crate) fn open_first_run_modal(&mut self, ctx: &mut ComponentContext<Self>) {
        if let Some(prev) = self.first_run_overlay.take() {
            ctx.overlays().close(prev);
        }
        let global_path = ctx
            .app_context()
            .and_then(|a| a.service::<ConfigStore>().cloned())
            .map_or_else(
                || ConfigLoader::new("nyscope").default_global_path(),
                |s| s.global_config_path(),
            );
        let project_path = self.project_config_target();
        let on_select = ctx.callback(NyScopeMsg::FirstRunAction);
        let modal = UiNode::Component(ComponentDescriptor::of::<FirstRunModal>(
            FirstRunModalProps {
                project_path: SharedStr::from(project_path.display().to_string()),
                global_path: SharedStr::from(global_path.display().to_string()),
                on_select,
            },
            NodeKey::Explicit(Key::from("nyscope-first-run-modal")),
        ));
        let cfg = ModalConfig::new()
            .trap_focus(true)
            .auto_focus(true)
            .close_on_escape(true)
            .backdrop(true)
            .clear_background(true)
            .width(Constraint::Length(74))
            .height(Constraint::Length(14))
            .alignment(Alignment::CENTER);
        let id = ctx.overlays().open_modal(cfg, modal);
        self.first_run_overlay = Some(id);
    }

    pub(crate) fn handle_first_run_choice(
        &mut self,
        choice: FirstRunChoice,
        ctx: &mut ComponentContext<Self>,
    ) {
        if let Some(oid) = self.first_run_overlay.take() {
            ctx.overlays().close(oid);
        }
        let store = ctx
            .app_context()
            .and_then(|a| a.service::<ConfigStore>().cloned())
            .unwrap_or_else(|| ConfigStore::new(self.loaded_config.clone()));

        match choice {
            FirstRunChoice::Project => {
                match store.init_project_config(&self.root_dir, &self.loaded_config.value, false) {
                    Ok((path, _)) => {
                        self.reload_config_and_scan(&store, ctx);
                        self.status_message = format!("Created {}", path.display());
                    }
                    Err(err) => self.status_message = format!("Init failed: {err}"),
                }
            }
            FirstRunChoice::Global => {
                match store.init_global_config(&self.loaded_config.value, false) {
                    Ok((path, _)) => {
                        self.reload_config_and_scan(&store, ctx);
                        self.status_message = format!("Created {}", path.display());
                    }
                    Err(err) => self.status_message = format!("Init failed: {err}"),
                }
            }
            FirstRunChoice::Both => {
                let g = store.init_global_config(&self.loaded_config.value, false);
                let p = store.init_project_config(&self.root_dir, &self.loaded_config.value, false);
                match (g, p) {
                    (Ok(_), Ok(_)) => {
                        self.reload_config_and_scan(&store, ctx);
                        self.status_message =
                            String::from("Created global config.toml & project .nyscope.toml");
                    }
                    (Err(err), _) | (_, Err(err)) => {
                        self.status_message = format!("Init failed: {err}");
                    }
                }
            }
            FirstRunChoice::Customize => {
                let _ = self.router.replace(NyScopeRoute::Config);
                self.status.set_route(NyScopeRoute::Config);
                self.status_message =
                    String::from("Edit thresholds and press Ctrl+S to save .nyscope.toml");
            }
            FirstRunChoice::Skip => {
                self.status_message = String::from("Using defaults (press 4 to configure anytime)");
            }
        }
    }

    fn reload_config_and_scan(&mut self, store: &ConfigStore, ctx: &ComponentContext<Self>) {
        if let Ok(reloaded) = store.load_for(Some(&self.root_dir), None) {
            self.config_fields = ConfigEditorFields::from_config(&reloaded.value);
            self.loaded_config = reloaded;
        }
        self.cached_deep_path = None;
        self.run_scan(ctx);
    }

    pub(crate) fn save_config_action(&mut self, ctx: &ComponentContext<Self>) {
        match self.config_fields.build_config(&self.loaded_config.value) {
            Ok(next_cfg) => {
                let target = self.project_config_target();
                let save_res = if let Some(store) = ctx
                    .app_context()
                    .and_then(|a| a.service::<ConfigStore>().cloned())
                {
                    store.save_project_config(&target, &next_cfg)
                } else {
                    ConfigStore::new(self.loaded_config.clone())
                        .save_project_config(&target, &next_cfg)
                };
                match save_res {
                    Ok(()) => {
                        self.loaded_config.value = next_cfg;
                        self.loaded_config.project_path = Some(target.clone());
                        self.config_error = None;
                        self.cached_deep_path = None;
                        self.run_scan(ctx);
                        self.status_message = format!("Saved {} & rescanned", target.display());
                    }
                    Err(err) => {
                        self.config_error = Some(err.to_string());
                        self.status_message = format!("Save failed: {err}");
                    }
                }
            }
            Err(err) => {
                self.config_error = Some(err.clone());
                self.status_message = format!("Validation error: {err}");
            }
        }
    }

    pub(crate) fn copy_ai_digest_action(&mut self, ctx: &ComponentContext<Self>) {
        let subset = ScanData {
            root: self.scan_data.root.clone(),
            thresholds: self.scan_data.thresholds.clone(),
            summary: self.scan_data.summary,
            files: self.filtered_files.clone(),
            directories: Vec::new(),
            languages: Vec::new(),
        };
        let digest = format_ai_scan_digest("NYSCOPE_SCAN", &subset, None, None);
        match self.set_clipboard(ctx, &digest) {
            Ok(()) => {
                self.status_message = format!(
                    "Copied AI digest ({} files) to clipboard",
                    self.filtered_files.len()
                );
            }
            Err(err) => self.status_message = format!("Clipboard error: {err}"),
        }
    }

    pub(crate) fn toggle_theme_action(&mut self, ctx: &mut ComponentContext<Self>) {
        self.theme_mode = self.theme_mode.toggled();
        self.loaded_config.value.appearance.theme = self.theme_mode.config_value().to_string();
        ctx.set_theme(self.theme_mode.to_theme(&self.loaded_config.value));
        if let Some(store) = ctx
            .app_context()
            .and_then(|a| a.service::<ConfigStore>().cloned())
        {
            let _ = store.save_theme_preference(self.theme_mode.config_value());
        }
        self.status_message = format!("Theme switched to {}", self.theme_mode.label());
    }

    pub(crate) fn resolve_palette_command(
        &mut self,
        id: &str,
        ctx: &mut ComponentContext<Self>,
    ) -> Option<NyScopeMsg> {
        if let Some(oid) = self.palette_overlay.take() {
            ctx.overlays().close(oid);
        }
        match id {
            "view.files" => Some(NyScopeMsg::Navigate(NyScopeRoute::Files)),
            "view.hotspots" => Some(NyScopeMsg::Navigate(NyScopeRoute::Hotspots)),
            "view.languages" => Some(NyScopeMsg::Navigate(NyScopeRoute::Languages)),
            "view.config" => Some(NyScopeMsg::Navigate(NyScopeRoute::Config)),
            "action.rescan" => Some(NyScopeMsg::Rescan),
            "action.toggle_over" => Some(NyScopeMsg::ToggleOnlyExceeded),
            "action.cycle_sort" => Some(NyScopeMsg::CycleSort),
            "action.copy_ai" => Some(NyScopeMsg::CopyAiDigest),
            "action.copy_path" => Some(NyScopeMsg::CopySelectedPath),
            "action.toggle_theme" => Some(NyScopeMsg::ToggleTheme),
            "action.help" => Some(NyScopeMsg::OpenHelp),
            "action.quit" => Some(NyScopeMsg::Quit),
            _ => None,
        }
    }
}
