//! Headless `TestBackend` snapshot & interaction tests for the NyScope Nyverune TUI.

mod common;

use common::build_sample_project;
use nyrui::prelude::*;
use nyscope::config::{ConfigStore, NyScopeConfig, load_layered_config};
use nyscope::tui::NyScopeTuiDriver;
use nyscope::tui::state::NyScopeRoute;
use std::fs;
use std::sync::Arc;

#[test]
fn tui_views_filter_sort_clipboard_ai_digest_and_config_save() {
    let ws = build_sample_project("tui-flow");
    let loaded =
        load_layered_config(Some(&ws.root), None, Some(&ws.global_cfg)).expect("load config");
    let store = ConfigStore::with_global_dir(loaded.clone(), &ws.global_cfg);
    let mem_clip = Clipboard::memory_with("999");

    let app_ctx = Arc::new(
        AppContext::new()
            .with_service(nyscope::scanner::AnalyzerService::new())
            .with_service(store)
            .with_service(mem_clip.clone()),
    );

    let mut driver = NyScopeTuiDriver::new(ws.root.clone(), loaded, app_ctx);
    assert_eq!(driver.current_route(), NyScopeRoute::Files);

    // 0. First run with no `.toml` shows Welcome setup modal; press Esc to skip for this flow
    let welcome = driver.render_to_string(120, 32).expect("render welcome");
    assert!(welcome.contains("Welcome to NyScope"));
    driver.press(KeyCode::Esc, KeyModifiers::NONE);

    // 1. Initial Files view renders giant.rs + File Inspector
    let frame1 = driver.render_to_string(120, 32).expect("render files");
    assert!(frame1.contains("NyScope"));
    assert!(frame1.contains("src/giant.rs"));
    assert!(frame1.contains("File Inspector"));
    assert!(frame1.contains("pub fn entry_point()"));

    // 2. Copy path (`c`) and copy compact AI digest (`y`) via MemoryClipboard
    driver.press(KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(mem_clip.get_text().expect("clip"), "src/giant.rs");

    driver.press(KeyCode::Char('y'), KeyModifiers::NONE);
    let ai_clip = mem_clip.get_text().expect("ai digest clip");
    assert!(ai_clip.starts_with("NYSCOPE_SCAN ") && ai_clip.contains("src/giant.rs"));

    // 3. Toggle only-exceeded (`o`) hides small.rs
    driver.press(KeyCode::Char('o'), KeyModifiers::NONE);
    let over_frame = driver.render_to_string(120, 32).expect("render over");
    assert!(over_frame.contains("src/giant.rs") && !over_frame.contains("src/small.rs"));
    driver.press(KeyCode::Char('o'), KeyModifiers::NONE);

    // 4. Live `/` filter (`lang:typescript`) and Esc clear
    driver.press(KeyCode::Char('/'), KeyModifiers::NONE);
    driver.type_text("lang:typescript");
    let filtered_frame = driver.render_to_string(120, 32).expect("render filtered");
    assert!(
        filtered_frame.contains("src/ui/widget.ts") && !filtered_frame.contains("src/giant.rs")
    );
    driver.press(KeyCode::Esc, KeyModifiers::NONE);
    assert!(
        driver
            .render_to_string(120, 32)
            .expect("cleared")
            .contains("src/giant.rs")
    );

    // 5. Switch to 2 Hotspots, 3 Languages, 4 Config
    driver.press(KeyCode::Char('2'), KeyModifiers::NONE);
    assert_eq!(driver.current_route(), NyScopeRoute::Hotspots);
    let hotspots_frame = driver.render_to_string(120, 32).expect("render hotspots");
    assert!(hotspots_frame.contains("Directory Hotspots") && hotspots_frame.contains("src/"));

    driver.press(KeyCode::Char('3'), KeyModifiers::NONE);
    assert_eq!(driver.current_route(), NyScopeRoute::Languages);
    let langs_frame = driver.render_to_string(120, 32).expect("render langs");
    assert!(langs_frame.contains("Language Breakdown") && langs_frame.contains("TypeScript"));

    // 6. Native Ctrl+X/Ctrl+V inside `4 Config` warn_lines field + Ctrl+S save
    driver.press(KeyCode::Char('4'), KeyModifiers::NONE);
    assert_eq!(driver.current_route(), NyScopeRoute::Config);
    assert!(
        driver
            .render_to_string(120, 32)
            .expect("cfg")
            .contains("Configuration & Thresholds")
    );

    driver.press(KeyCode::Char('x'), KeyModifiers::CONTROL);
    mem_clip.set_text("150").expect("seed 150");
    driver.press(KeyCode::Char('v'), KeyModifiers::CONTROL);
    driver.press(KeyCode::Char('s'), KeyModifiers::CONTROL);

    let cfg_after = driver
        .render_to_string(120, 32)
        .expect("render config after save");
    let saved_toml = fs::read_to_string(ws.root.join(".nyscope.toml")).unwrap_or_else(|err| {
        panic!(".nyscope.toml must be written ({err}); screen:\n{cfg_after}")
    });
    assert!(
        saved_toml.contains("warn_lines = 150"),
        "got:\n{saved_toml}"
    );

    // 7. Theme toggle (`Ctrl+T`) persists globally
    driver.press(KeyCode::Char('t'), KeyModifiers::CONTROL);
    let global_saved = fs::read_to_string(ws.global_cfg.join("config.toml"))
        .expect("global config.toml written on theme toggle");
    assert!(global_saved.contains("theme = \"light\""));

    // 8. Leave Config with Esc, test Command Palette (`Ctrl+P`), Help (`?`), and Quit (`q` -> `y`)
    driver.press(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(driver.current_route(), NyScopeRoute::Files);

    driver.press(KeyCode::Char('p'), KeyModifiers::CONTROL);
    assert!(
        driver
            .render_to_string(120, 32)
            .expect("pal")
            .contains("NyScope Command Palette")
    );
    driver.press(KeyCode::Esc, KeyModifiers::NONE);

    driver.press(KeyCode::Char('?'), KeyModifiers::NONE);
    assert!(
        driver
            .render_to_string(120, 32)
            .expect("help")
            .contains("NyScope Quick Guide")
    );
    driver.press(KeyCode::Esc, KeyModifiers::NONE);

    assert!(!driver.should_quit());
    driver.press(KeyCode::Char('q'), KeyModifiers::NONE);
    assert!(
        driver
            .render_to_string(120, 32)
            .expect("quit")
            .contains("Exit NyScope?")
    );
    driver.press(KeyCode::Char('y'), KeyModifiers::NONE);
    assert!(driver.should_quit());

    let _ = NyScopeConfig::default();
}

#[test]
fn tui_first_run_creates_both_tomls_and_skips_on_subsequent_launch() {
    let ws = build_sample_project("tui-first-run");
    let loaded =
        load_layered_config(Some(&ws.root), None, Some(&ws.global_cfg)).expect("load config");
    assert!(loaded.sources.is_empty());

    let store = ConfigStore::with_global_dir(loaded.clone(), &ws.global_cfg);
    let app_ctx = Arc::new(
        AppContext::new()
            .with_service(nyscope::scanner::AnalyzerService::new())
            .with_service(store)
            .with_service(Clipboard::memory()),
    );

    let mut driver = NyScopeTuiDriver::new(ws.root.clone(), loaded, app_ctx);
    let screen = driver.render_to_string(120, 32).expect("render modal");
    assert!(screen.contains("Welcome to NyScope — Initial Setup"));

    // Press `b` to create both global `config.toml` and project `.nyscope.toml`
    driver.press(KeyCode::Char('b'), KeyModifiers::NONE);

    let global_toml =
        fs::read_to_string(ws.global_cfg.join("config.toml")).expect("global config.toml created");
    let project_toml =
        fs::read_to_string(ws.root.join(".nyscope.toml")).expect("project .nyscope.toml created");
    assert!(global_toml.contains("[appearance]"));
    assert!(project_toml.contains("[thresholds]"));

    // Subsequent launch finds both layers and MUST NOT show the setup modal again
    let reloaded =
        load_layered_config(Some(&ws.root), None, Some(&ws.global_cfg)).expect("reload config");
    assert_eq!(reloaded.sources.len(), 2);
    let store2 = ConfigStore::with_global_dir(reloaded.clone(), &ws.global_cfg);
    let app_ctx2 = Arc::new(
        AppContext::new()
            .with_service(nyscope::scanner::AnalyzerService::new())
            .with_service(store2)
            .with_service(Clipboard::memory()),
    );
    let mut driver2 = NyScopeTuiDriver::new(ws.root.clone(), reloaded, app_ctx2);
    let screen2 = driver2
        .render_to_string(120, 32)
        .expect("render second run");
    assert!(
        !screen2.contains("Welcome to NyScope — Initial Setup"),
        "modal should not appear once config exists"
    );
}

#[test]
fn tui_first_run_customize_opens_config_tab() {
    let ws = build_sample_project("tui-first-run-custom");
    let loaded =
        load_layered_config(Some(&ws.root), None, Some(&ws.global_cfg)).expect("load config");
    let store = ConfigStore::with_global_dir(loaded.clone(), &ws.global_cfg);
    let app_ctx = Arc::new(
        AppContext::new()
            .with_service(nyscope::scanner::AnalyzerService::new())
            .with_service(store)
            .with_service(Clipboard::memory()),
    );

    let mut driver = NyScopeTuiDriver::new(ws.root.clone(), loaded, app_ctx);
    driver.press(KeyCode::Char('c'), KeyModifiers::NONE);
    assert_eq!(driver.current_route(), NyScopeRoute::Config);
    let screen = driver.render_to_string(120, 32).expect("render config");
    assert!(screen.contains("Configuration & Thresholds"));
}
