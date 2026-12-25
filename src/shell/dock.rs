//! Oxid-inspired dock model, intentionally rendered without Liquid Glass.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockItem {
    pub id: String,
    pub label: String,
    pub target: Option<String>,
    pub pinned: bool,
    pub running: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DockState {
    pub items: Vec<DockItem>,
}

impl Default for DockState {
    fn default() -> Self {
        Self {
            items: vec![
                DockItem { id: "explorer".into(), label: "Archivos".into(), target: None, pinned: true, running: false },
                DockItem { id: "launcher".into(), label: "Aplicaciones".into(), target: None, pinned: true, running: false },
                DockItem { id: "settings".into(), label: "Ajustes".into(), target: None, pinned: true, running: false },
            ],
        }
    }
}

impl DockState {
    /// Pinned and running apps are visible; closed, unpinned apps are not.
    pub fn visible_items(&self) -> impl Iterator<Item = &DockItem> {
        self.items.iter().filter(|item| item.pinned || item.running)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dock_hides_closed_unpinned_apps() {
        let dock = DockState { items: vec![
            DockItem { id: "a".into(), label: "Pinned".into(), target: None, pinned: true, running: false },
            DockItem { id: "b".into(), label: "Running".into(), target: None, pinned: false, running: true },
            DockItem { id: "c".into(), label: "Hidden".into(), target: None, pinned: false, running: false },
        ]};
        assert_eq!(dock.visible_items().count(), 2);
    }
}
