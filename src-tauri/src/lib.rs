pub mod application;
pub mod domain;

fn startup_checkpoint(stage: &str, started: std::time::Instant) {
    if std::env::var_os("FLUFFYTARROT_PROFILE_STARTUP").is_some() {
        eprintln!("FluffyTarrot startup {stage}: {:.3} ms", started.elapsed().as_secs_f64() * 1000.0);
    }
}

pub fn run() {
    let started = std::time::Instant::now();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(move |app| {
            startup_checkpoint("tauri-setup-entry", started);
            use tauri::Manager;
            let legacy_data = app.path().app_data_dir()?;
            let legacy_web = app.path().app_local_data_dir()?;
            let recovery = application::profile_recovery::ProfileRecovery::new(app.handle(), legacy_data.clone(), legacy_web)?;
            let app_data = recovery.directory();
            let ai_source = recovery.legacy_ai_directory(legacy_data);
            let web_data = app_data.join("webview");
            app.manage(recovery);
            let database = app_data.join("reading-history.sqlite3");
            app.manage(application::yumiko_chat_storage::ChatStore(app_data.join("yumiko-chat.sqlite3")));
            let service = application::reading_flow::ReadingFlowService::load(database)
                .map_err(std::io::Error::other)?;
            app.manage(std::sync::Arc::new(service));
            startup_checkpoint("classic-ready", started);
            let local_ai_data = app.path().local_data_dir()
                .map(|root| root.join(&app.config().identifier).join("FluffyTarrot"))
                .unwrap_or_default();
            let local_ai = application::local_ai::LocalAiManager::new(ai_source, local_ai_data);
            app.manage(local_ai);
            startup_checkpoint("ai-state-registered", started);
            for window in &app.config().app.windows {
                tauri::WebviewWindowBuilder::from_config(app, window)?
                    .data_directory(web_data.clone())
                    .build()?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            application::profile_recovery::list_profile_recovery,
            application::profile_recovery::choose_profile_recovery,
            application::profile_recovery::restore_profile_copy,
            application::profile_recovery::restart_after_recovery,
            application::reading_flow::analyze_question,
            application::reading_flow::get_card_catalog,
            application::reading_flow::get_spread_catalog,
            application::reading_flow::recommend_spreads,
            application::reading_flow::create_reading,
            application::reading_flow::restore_reading_state,
            application::reading_flow::interpret_snapshot,
            application::reading_flow::run_experimental_reading_interpretation,
            application::reading_flow::cancel_experimental_reading_interpretation,
            application::reading_flow::reserve_experimental_reading_interpretation,
            application::reading_flow::cancel_local_ai_diagnostics,
            application::reading_flow::reserve_local_ai_diagnostics,
            application::reading_flow::retry_save_reading,
            application::reading_flow::list_reading_history,
            application::reading_flow::list_unknown_reading_reservations,
            application::reading_flow::rename_reading,
            application::reading_flow::delete_reading,
            application::reading_flow::get_history_storage_status,
            application::local_ai::get_local_ai_status,
            application::local_ai::set_yumiko_ai_enabled,
            application::local_ai::start_local_model,
            application::local_ai::stop_local_model,
            application::local_ai::choose_local_ai_location,
            application::local_ai::restore_local_ai_location,
            application::local_ai::open_local_ai_location,
            application::local_ai::download_experimental_model,
            application::local_ai::cancel_experimental_model_download,
            application::local_ai::delete_experimental_model,
            application::local_ai::download_local_ai_runtime,
            application::local_ai::cancel_local_ai_runtime_download,
            application::local_ai::delete_local_ai_runtime,
            application::local_ai::check_local_ai_model,
            application::yumiko_chat::get_yumiko_chat_readiness,
            application::yumiko_chat::reserve_yumiko_chat,
            application::yumiko_chat::generate_yumiko_chat,
            application::yumiko_chat::cancel_yumiko_chat,
            application::yumiko_chat_storage::list_yumiko_conversations,
            application::yumiko_chat_storage::create_yumiko_conversation,
            application::yumiko_chat_storage::load_yumiko_conversation,
            application::yumiko_chat_storage::save_yumiko_user_message,
            application::yumiko_chat_storage::save_yumiko_assistant_message,
            application::yumiko_chat_storage::delete_yumiko_conversation,
            application::yumiko_chat_storage::update_yumiko_conversation_title,
            application::updates::get_application_build,
            application::updates::check_for_updates,
        ])
        .build(tauri::generate_context!())
        .expect("error while building FluffyTarrot")
        .run(|app, event| {
            if matches!(event, tauri::RunEvent::Exit) {
                use tauri::Manager;
                app.state::<application::local_ai::LocalAiManager>().shutdown();
            }
        });
}
