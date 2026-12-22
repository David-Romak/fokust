use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: u64,
    pub title: String,
    pub done: bool,
    #[serde(default)]
    pub pomodoros: u32,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct StoredTasks {
    #[serde(default)]
    items: Vec<Task>,
    #[serde(default)]
    active_id: Option<u64>,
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

    pub fn default_path() -> Option<PathBuf> {
        dirs::data_local_dir().map(|dir| dir.join("fokust").join("tasks.json"))
    }

    pub fn load_default() -> Self {
        Self::default_path()
            .map(|path| Self::load_from(&path))
            .unwrap_or_default()
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::new();
        };
        let Ok(stored) = serde_json::from_str::<StoredTasks>(&raw) else {
            return Self::new();
        };

        let next_id = stored.items.iter().map(|t| t.id).max().unwrap_or(0);
        let active_id = stored
            .active_id
            .filter(|id| stored.items.iter().any(|t| t.id == *id && !t.done));

        Self {
            items: stored.items,
            selected: 0,
            active_id,
            next_id,
        }
    }

    pub fn save_default(&self) -> io::Result<()> {
        let Some(path) = Self::default_path() else {
            return Ok(());
        };
        self.save_to(&path)
    }

    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let payload = StoredTasks {
            items: self.items.clone(),
            active_id: self.active_id,
        };
        let body = serde_json::to_string_pretty(&payload).map_err(io::Error::other)?;
        fs::write(path, body)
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
            pomodoros: 0,
        });
        self.selected = self.items.len() - 1;
        if self.active_id.is_none() {
            self.active_id = Some(id);
        }
        Some(id)
    }

    pub fn increment_active_pomodoro(&mut self) {
        let Some(id) = self.active_id else {
            return;
        };
        if let Some(task) = self.items.iter_mut().find(|t| t.id == id) {
            task.pomodoros += 1;
        }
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
    use std::time::{SystemTime, UNIX_EPOCH};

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

    #[test]
    fn roundtrips_tasks_and_pomodoro_counts_on_disk() {
        let unique = format!(
            "fokust-tasks-{}-{}.json",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let path = std::env::temp_dir().join(unique);

        let mut list = TaskList::new();
        let first = list.add("ship persistence").unwrap();
        list.increment_active_pomodoro();
        list.increment_active_pomodoro();
        list.add("add charts");
        list.save_to(&path).unwrap();

        let mut reloaded = TaskList::load_from(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(reloaded.items().len(), 2);
        assert_eq!(reloaded.active_id(), Some(first));
        assert_eq!(reloaded.active_task().unwrap().pomodoros, 2);

        // Next added ID must not collide with previously saved IDs.
        let third = reloaded.add("polish readme").unwrap();
        assert!(third > 2);
    }
}
