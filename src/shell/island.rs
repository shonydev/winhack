//! Dynamic Island state model. Rendering and Windows event integration are separate steps.

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IslandState {
    pub expanded: bool,
    pub status_text: Option<String>,
    pub notification_count: u32,
}
