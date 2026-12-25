//! Application launcher model. Discovery of Start Menu shortcuts is added behind this boundary.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LauncherState {
    pub open: bool,
    pub query: String,
}
