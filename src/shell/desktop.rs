//! Desktop surface model. Wallpaper and icon persistence will be implemented here;
//! this first layer deliberately does not change Windows desktop or registry state.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopState {
    pub wallpaper: Option<String>,
    pub icons_visible: bool,
}

impl Default for DesktopState {
    fn default() -> Self {
        Self { wallpaper: None, icons_visible: true }
    }
}

impl DesktopState {
    pub fn set_wallpaper(&mut self, path: impl Into<String>) {
        self.wallpaper = Some(path.into());
    }
}
