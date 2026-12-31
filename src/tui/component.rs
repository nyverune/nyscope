//! `Component` lifecycle (`create`, `update`, `render`) for [`NyScopeApp`].

use crate::scanner::ScanData;
use crate::tui::app::{NyScopeApp, NyScopeAppProps, NyScopeMsg};
use crate::tui::config_form::ConfigEditorFields;
use crate::tui::state::{NyScopeRoute, ThemeMode};
use crate::tui::views;
use nyrui::prelude::*;
use std::path::Path;
use std::rc::Rc;

impl Component for NyScopeApp {
    type Props = NyScopeAppProps;
    type Message = NyScopeMsg;

    fn create(props: &Self::Props, ctx: &mut ComponentContext<Self>) -> Self {
        let cfg = &props.loaded_config.value;
        let theme_mode = ThemeMode::from_config(cfg);
        ctx.set_theme(theme_mode.to_theme(cfg));

        let mut app = Self {
            root_dir: props.root.clone(),
            loaded_config: props.loaded_config.clone(),
            theme_mode,
            router: Router::new(NyScopeRoute::Files),
            status: props.status.clone(),
            scan_data: ScanData {
                root: props.root.display().to_string(),
                thresholds: cfg.thresholds.clone(),
                summary: Default::default(),
                files: Vec::new(),
                directories: Vec::new(),
                languages: Vec::new(),
            },
            filtered_files: Vec::new(),
            selected_idx: 0,
            cached_deep_path: None,
            cached_deep_details: None,
            sort: cfg.output.sort,
            ascending: cfg.output.ascending,
            only_exceeded: cfg.output.only_exceeded,
            filter_open: false,
            filter_query: String::new(),
            config_fields: ConfigEditorFields::from_config(cfg),
            config_error: None,
            status_message: String::from("Ready"),
            palette_overlay: None,
            first_run_overlay: None,
            help_overlay: None,
            quit_overlay: None,
        };
        app.status.set_route(NyScopeRoute::Files);
        app.run_scan(ctx);
        if app.loaded_config.sources.is_empty() {
            app.open_first_run_modal(ctx);
        }
        app
    }

    fn update(&mut self, msg: Self::Message, ctx: &mut ComponentContext<Self>) -> ShouldRender {
        match msg {
            NyScopeMsg::Navigate(route) => {
                let _ = self.router.replace(route);
                self.status.set_route(route);
                if route != NyScopeRoute::Files {
                    self.filter_open = false;
                    self.status.set_filter_open(false);
                }
                ShouldRender::Yes
            }
            NyScopeMsg::NextTab => {
                let next = self.router.current().next();
                let _ = self.router.replace(next);
                self.status.set_route(next);
                self.filter_open = false;
                self.status.set_filter_open(false);
                ShouldRender::Yes
            }
            NyScopeMsg::StartFilter => {
                let _ = self.router.replace(NyScopeRoute::Files);
                self.status.set_route(NyScopeRoute::Files);
                self.filter_open = true;
                self.status.set_filter_open(true);
                ShouldRender::Yes
            }
            NyScopeMsg::SetFilterQuery(q) => {
                self.filter_query = q;
                self.rebuild_filtered_files();
                ShouldRender::Yes
            }
            NyScopeMsg::CommitFilter => {
                self.filter_open = false;
                self.status.set_filter_open(false);
                ShouldRender::Yes
            }
            NyScopeMsg::ClearOrQuit => {
                if self.filter_open || !self.filter_query.is_empty() {
                    self.filter_open = false;
                    self.status.set_filter_open(false);
                    self.filter_query.clear();
                    self.rebuild_filtered_files();
                    self.status_message = String::from("Cleared filter");
                } else if *self.router.current() != NyScopeRoute::Files {
                    let _ = self.router.replace(NyScopeRoute::Files);
                    self.status.set_route(NyScopeRoute::Files);
                } else {
                    self.open_quit_modal(ctx);
                }
                ShouldRender::Yes
            }
            NyScopeMsg::CycleSort => {
                self.sort = self.sort.next();
                self.rebuild_filtered_files();
                self.status_message = format!("Sorted by {}", self.sort.label());
                ShouldRender::Yes
            }
            NyScopeMsg::ReverseSort => {
                self.ascending = !self.ascending;
                self.rebuild_filtered_files();
                self.status_message = format!(
                    "Sort direction: {}",
                    if self.ascending {
                        "ascending"
                    } else {
                        "descending"
                    }
                );
                ShouldRender::Yes
            }
            NyScopeMsg::ToggleOnlyExceeded => {
                self.only_exceeded = !self.only_exceeded;
                self.rebuild_filtered_files();
                self.status_message = if self.only_exceeded {
                    String::from("Showing exceeded files only")
                } else {
                    String::from("Showing all scanned files")
                };
                ShouldRender::Yes
            }
            NyScopeMsg::SelectFileIndex(idx) => {
                if idx < self.filtered_files.len() {
                    self.selected_idx = idx;
                    self.refresh_selected_deep_details();
                }
                ShouldRender::Yes
            }
            NyScopeMsg::ActivateFileIndex(idx) => {
                if let Some(f) = self.filtered_files.get(idx) {
                    let full = Path::new(&self.scan_data.root).join(&f.path);
                    self.status.queue_open_editor(full);
                    self.status_message = format!("Opening {} in editor...", f.path);
                }
                ShouldRender::Yes
            }
            NyScopeMsg::OpenSelectedInEditor => {
                if let Some(f) = self.selected_finding() {
                    let full = Path::new(&self.scan_data.root).join(&f.path);
                    self.status.queue_open_editor(full);
                    self.status_message = format!("Opening {} in editor...", f.path);
                }
                ShouldRender::Yes
            }
            NyScopeMsg::CopySelectedPath => {
                if let Some(path) = self.selected_finding().map(|f| f.path.clone()) {
                    match self.set_clipboard(ctx, &path) {
                        Ok(()) => self.status_message = format!("Copied path: {path}"),
                        Err(err) => self.status_message = format!("Clipboard error: {err}"),
                    }
                }
                ShouldRender::Yes
            }
            NyScopeMsg::CopyAiDigest => {
                self.copy_ai_digest_action(ctx);
                ShouldRender::Yes
            }
            NyScopeMsg::FilterByDirectory(dir) => {
                self.apply_directory_filter(dir.as_str());
                ShouldRender::Yes
            }
            NyScopeMsg::FilterByLanguageIndex(idx) => {
                self.apply_language_filter(idx);
                ShouldRender::Yes
            }
            NyScopeMsg::Rescan => {
                self.cached_deep_path = None;
                self.run_scan(ctx);
                ShouldRender::Yes
            }
            NyScopeMsg::SaveConfig => {
                self.save_config_action(ctx);
                ShouldRender::Yes
            }
            NyScopeMsg::ToggleTheme => {
                self.toggle_theme_action(ctx);
                ShouldRender::Yes
            }
            NyScopeMsg::OpenPalette => {
                self.open_palette(ctx);
                ShouldRender::Yes
            }
            NyScopeMsg::ExecutePaletteCommand(id) => {
                if let Some(next_msg) = self.resolve_palette_command(id.as_str(), ctx) {
                    return self.update(next_msg, ctx);
                }
                ShouldRender::Yes
            }
            NyScopeMsg::FirstRunAction(choice) => {
                self.handle_first_run_choice(choice, ctx);
                ShouldRender::Yes
            }
            NyScopeMsg::OpenHelp => {
                self.open_help(ctx);
                ShouldRender::Yes
            }
            NyScopeMsg::CloseHelp => {
                if let Some(oid) = self.help_overlay.take() {
                    ctx.overlays().close(oid);
                }
                ShouldRender::Yes
            }
            NyScopeMsg::OpenQuitModal => {
                self.open_quit_modal(ctx);
                ShouldRender::Yes
            }
            NyScopeMsg::CancelQuit => {
                if let Some(oid) = self.quit_overlay.take() {
                    ctx.overlays().close(oid);
                }
                ShouldRender::Yes
            }
            NyScopeMsg::Quit => {
                self.status.request_quit();
                ShouldRender::No
            }
        }
    }

    fn render(&self, _props: &Self::Props, ctx: &RenderContext<Self>) -> UiNode {
        let theme = ctx.theme();
        let route = *self.router.current();
        let on_tab =
            ctx.callback(|idx: usize| NyScopeMsg::Navigate(NyScopeRoute::from_tab_index(idx)));
        let header = views::render_header(
            &theme,
            self.theme_mode,
            route,
            &self.scan_data,
            self.sort,
            self.ascending,
            self.only_exceeded,
            on_tab,
        );

        let body = match route {
            NyScopeRoute::Files => views::render_files_view(
                &theme,
                Rc::from(self.filtered_files.clone()),
                self.selected_idx,
                self.selected_finding(),
                self.cached_deep_details.as_ref(),
                self.filter_open,
                &self.filter_query,
                ctx.callback(NyScopeMsg::SetFilterQuery),
                ctx.callback(|_: String| NyScopeMsg::CommitFilter),
                ctx.callback(NyScopeMsg::SelectFileIndex),
                ctx.callback(NyScopeMsg::ActivateFileIndex),
            ),
            NyScopeRoute::Hotspots => views::render_hotspots_view(
                &theme,
                &self.scan_data,
                ctx.callback(NyScopeMsg::FilterByDirectory),
            ),
            NyScopeRoute::Languages => views::render_languages_view(
                &theme,
                &self.scan_data,
                ctx.callback(NyScopeMsg::FilterByLanguageIndex),
            ),
            NyScopeRoute::Config => views::render_config_view(
                &theme,
                &self.global_config_path(ctx),
                &self.project_config_target(),
                &self.loaded_config.sources,
                &self.loaded_config.value,
                &self.config_fields,
                self.config_error.as_deref(),
                ctx.callback(|_: String| NyScopeMsg::SaveConfig),
            ),
        };

        let footer = views::render_status_bar(route, &self.status_message, self.only_exceeded);

        Column::new()
            .child_with(Constraint::Length(3), header)
            .child_with(Constraint::Min(10), body)
            .child_with(Constraint::Length(1), footer)
            .into_node()
    }
}
