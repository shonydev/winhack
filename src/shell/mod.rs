//! Shell composition and state. Kept independent from the file explorer so applications
//! can be added or replaced without coupling them to the desktop chrome.

pub mod desktop;
pub mod dock;
pub mod island;
pub mod launcher;
pub mod settings;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActiveSurface {
    #[default]
    Desktop,
    Explorer,
    Launcher,
    Settings,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShellState {
    pub active: ActiveSurface,
    pub desktop: desktop::DesktopState,
    pub dock: dock::DockState,
    pub island: island::IslandState,
    pub launcher: launcher::LauncherState,
    pub settings: settings::SettingsState,
}

impl Default for ShellState {
    fn default() -> Self {
        Self {
            active: ActiveSurface::Desktop,
            desktop: desktop::DesktopState::default(),
            dock: dock::DockState::default(),
            island: island::IslandState::default(),
            launcher: launcher::LauncherState::default(),
            settings: settings::SettingsState::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_starts_on_desktop_without_enabling_system_shell_replacement() {
        let state = ShellState::default();
        assert_eq!(state.active, ActiveSurface::Desktop);
        assert!(!state.settings.replace_windows_shell);
    }
}
