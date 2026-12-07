#[cfg(test)]
use warpui::App;

#[cfg(test)]
pub fn initialize_settings_for_tests(app: &mut App) {
    use warp_core::execution_mode::ExecutionMode;
    initialize_settings_for_tests_with_mode(app, ExecutionMode::App);
}

#[cfg(test)]
pub fn initialize_settings_for_tests_with_mode(
    app: &mut App,
    mode: warp_core::execution_mode::ExecutionMode,
) {
    let is_headless = matches!(mode, warp_core::execution_mode::ExecutionMode::Headless);
    initialize_settings_for_tests_with_mode_and_headlessness(app, mode, is_headless);
}

#[cfg(test)]
pub fn initialize_settings_for_tests_with_mode_and_headlessness(
    app: &mut App,
    mode: warp_core::execution_mode::ExecutionMode,
    is_headless: bool,
) {
    use warp_core::{execution_mode::AppExecutionMode, semantic_selection::SemanticSelection};
    use {
        crate::search::command_search::settings::CommandSearchSettings,
        crate::settings::AISettings, crate::settings::AccessibilitySettings,
        crate::settings::AliasExpansionSettings, crate::settings::AppEditorSettings,
        crate::settings::BlockVisibilitySettings, crate::settings::CodeSettings,
        crate::settings::DebugSettings, crate::settings::FontSettings,
        crate::settings::GPUSettings, crate::settings::InputModeSettings,
        crate::settings::InputSettings, crate::settings::PaneSettings,
        crate::settings::ScrollSettings, crate::settings::SelectionSettings,
        crate::settings::ThemeSettings, crate::settings::VimBannerSettings,
        crate::settings::app_icon::AppIconSettings,
        crate::settings::init_and_register_user_preferences, crate::terminal::BlockListSettings,
        crate::terminal::general_settings::GeneralSettings,
        crate::terminal::keys_settings::KeysSettings,
        crate::terminal::ligature_settings::LigatureSettings,
        crate::terminal::safe_mode_settings::SafeModeSettings,
        crate::terminal::session_settings::SessionSettings,
        crate::terminal::settings::TerminalSettings,
        crate::terminal::warpify::settings::WarpifySettings, crate::undo_close::UndoCloseSettings,
        crate::user_config::WarpConfig, crate::window_settings::WindowSettings,
        crate::workspace::tab_settings::TabSettings, settings::manager::SettingsManager,
    };
    app.add_singleton_model(|ctx| AppExecutionMode::new_with_headlessness(mode, is_headless, ctx));

    app.update(init_and_register_user_preferences);
    app.add_singleton_model(|_ctx| SettingsManager::default());
    app.add_singleton_model(WarpConfig::mock);

    AccessibilitySettings::register(app);
    app.update(AISettings::register_and_subscribe_to_events);
    AliasExpansionSettings::register(app);
    AppEditorSettings::register(app);
    BlockVisibilitySettings::register(app);
    BlockListSettings::register(app);
    CommandSearchSettings::register(app);
    DebugSettings::register(app);
    AppIconSettings::register(app);
    #[cfg(feature = "local_fs")]
    {
        crate::util::file::external_editor::EditorSettings::register(app);
    }

    FontSettings::register(app);
    GeneralSettings::register(app);
    GPUSettings::register(app);
    InputModeSettings::register(app);
    InputSettings::register(app);
    KeysSettings::register(app);
    LigatureSettings::register(app);

    SafeModeSettings::register(app);
    ScrollSettings::register(app);
    SelectionSettings::register(app);
    app.update(|ctx| {
        WarpifySettings::register(ctx);
    });
    SessionSettings::register(app);
    TabSettings::register(app);
    TerminalSettings::register(app);
    PaneSettings::register(app);
    ThemeSettings::register(app);
    UndoCloseSettings::register(app);
    VimBannerSettings::register(app);
    WindowSettings::register(app);
    CodeSettings::register(app);
    SemanticSelection::register(app);

    app.update(|ctx| {
        // Register a no-op secure storage provider for testing.
        warpui_extras::secure_storage::register_noop("test", ctx);
    });
}
