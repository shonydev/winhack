//! User preferences. System-level shell switching is opt-in and disabled by default.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsState {
    pub start_with_windows: bool,
    pub replace_windows_shell: bool,
    pub show_desktop_icons: bool,
    pub liquid_glass: bool,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self {
            start_with_windows: false,
            replace_windows_shell: false,
            show_desktop_icons: true,
            liquid_glass: false,
        }
    }
}
