#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Default, Clone)]
pub struct TaskList {
    items: Vec<Task>,
    selected: usize,
    active_id: Option<u64>,
    next_id: u64,
}

impl TaskList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn items(&self) -> &[Task] {
        &self.items
    }

    pub fn selected_index(&self) -> Option<usize> {
        if self.items.is_empty() {
            None
        } else {
            Some(self.selected.min(self.items.len() - 1))
        }
    }

    pub fn active_id(&self) -> Option<u64> {
        self.active_id
    }

    pub fn active_task(&self) -> Option<&Task> {
        let id = self.active_id?;
        self.items.iter().find(|t| t.id == id)
    }

    pub fn add(&mut self, title: &str) -> Option<u64> {
        let cleaned = title.trim();
        if cleaned.is_empty() {
            return None;
        }

        self.next_id += 1;
        let id = self.next_id;
        self.items.push(Task {
            id,
            title: cleaned.to_string(),
            done: false,
        });
        self.selected = self.items.len() - 1;
        if self.active_id.is_none() {
            self.active_id = Some(id);
        }
        Some(id)
    }

    pub fn select_next(&mut self) {
        if !self.items.is_empty() && self.selected + 1 < self.items.len() {
            self.selected += 1;
        }
    }

    pub fn select_prev(&mut self) {
        self.selected = self.selected.saturating_sub(1);
    }

    pub fn activate_selected(&mut self) {
        let Some(idx) = self.selected_index() else {
            return;
        };
        let task = &self.items[idx];
        if task.done {
            return;
        }
        if self.active_id == Some(task.id) {
            self.active_id = None;
        } else {
            self.active_id = Some(task.id);
        }
    }

    pub fn toggle_selected(&mut self) {
        let Some(idx) = self.selected_index() else {
            return;
        };
        self.items[idx].done = !self.items[idx].done;
        if self.items[idx].done && self.active_id == Some(self.items[idx].id) {
            self.active_id = None;
        }
    }

    pub fn delete_selected(&mut self) {
        let Some(idx) = self.selected_index() else {
            return;
        };
        let removed = self.items.remove(idx);
        if self.active_id == Some(removed.id) {
            self.active_id = None;
        }
        if self.items.is_empty() {
            self.selected = 0;
        } else if self.selected >= self.items.len() {
            self.selected = self.items.len() - 1;
        }
    }

    pub fn clear_done(&mut self) {
        self.items.retain(|t| !t.done);
        if let Some(active) = self.active_id
            && !self.items.iter().any(|t| t.id == active)
        {
            self.active_id = None;
        }
        if self.items.is_empty() {
            self.selected = 0;
        } else {
            self.selected = self.selected.min(self.items.len() - 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_tasks_ignores_blank_and_auto_activates_first() {
        let mut list = TaskList::new();
        assert_eq!(list.add("   "), None);
        assert!(list.items().is_empty());

        let first = list.add("  write timer tests  ").unwrap();
        assert_eq!(list.active_id(), Some(first));
        assert_eq!(list.active_task().unwrap().title, "write timer tests");

        let second = list.add("build task queue").unwrap();
        assert_eq!(list.active_id(), Some(first));
        assert_eq!(list.selected_index(), Some(1));
        assert_ne!(first, second);
    }

    #[test]
    fn toggles_done_and_clears_completed_tasks() {
        let mut list = TaskList::new();
        let first = list.add("draft ui").unwrap();
        let second = list.add("wire keys").unwrap();

        list.select_prev();
        assert_eq!(list.selected_index(), Some(0));
        list.toggle_selected();
        assert!(list.items()[0].done);
        assert_eq!(list.active_id(), None);

        list.select_next();
        list.activate_selected();
        assert_eq!(list.active_id(), Some(second));

        list.clear_done();
        assert_eq!(list.items().len(), 1);
        assert_eq!(list.items()[0].id, second);
        assert_eq!(list.active_id(), Some(second));
        assert_ne!(first, second);
    }

    #[test]
    fn deleting_selected_clamps_index_and_clears_active() {
        let mut list = TaskList::new();
        list.add("one");
        let two = list.add("two").unwrap();
        list.activate_selected();
        assert_eq!(list.active_id(), Some(two));

        list.delete_selected();
        assert_eq!(list.items().len(), 1);
        assert_eq!(list.selected_index(), Some(0));
        assert_eq!(list.active_id(), None);
    }
}
