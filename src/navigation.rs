use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct NavigationHistory {
    entries: Vec<PathBuf>,
    cursor: usize,
}

impl NavigationHistory {
    pub fn new(initial_path: PathBuf) -> Self {
        Self { entries: vec![initial_path], cursor: 0 }
    }

    pub fn current(&self) -> &Path {
        &self.entries[self.cursor]
    }

    pub fn can_go_back(&self) -> bool {
        self.cursor > 0
    }

    pub fn can_go_forward(&self) -> bool {
        self.cursor + 1 < self.entries.len()
    }

    pub fn push(&mut self, path: PathBuf) {
        if self.current() == path {
            return;
        }
        self.entries.truncate(self.cursor + 1);
        self.entries.push(path);
        self.cursor = self.entries.len() - 1;
    }

    pub fn back(&mut self) -> Option<&Path> {
        if self.can_go_back() {
            self.cursor -= 1;
            Some(self.current())
        } else {
            None
        }
    }

    pub fn forward(&mut self) -> Option<&Path> {
        if self.can_go_forward() {
            self.cursor += 1;
            Some(self.current())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_and_forward_follow_navigation_order() {
        let mut history = NavigationHistory::new(PathBuf::from("C:/"));
        history.push(PathBuf::from("C:/Users"));
        history.push(PathBuf::from("C:/Users/Public"));
        assert_eq!(history.back(), Some(Path::new("C:/Users")));
        assert_eq!(history.back(), Some(Path::new("C:/")));
        assert_eq!(history.forward(), Some(Path::new("C:/Users")));
    }

    #[test]
    fn new_navigation_discards_forward_history() {
        let mut history = NavigationHistory::new(PathBuf::from("C:/"));
        history.push(PathBuf::from("C:/A"));
        history.push(PathBuf::from("C:/B"));
        history.back();
        history.push(PathBuf::from("C:/C"));
        assert!(!history.can_go_forward());
        assert_eq!(history.current(), Path::new("C:/C"));
    }
}
