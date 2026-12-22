use anyhow::{Context, Result};
use comfy_table::Cell;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub enum Status {
    Open,
    InProgress,
    Resolved,
    Closed,
}

pub const STATUSES: [Status; 4] = [
    Status::Open,
    Status::InProgress,
    Status::Resolved,
    Status::Closed,
];

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Story {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub status: Status,
    pub epic_id: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Epic {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub status: Status,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Database {
    sequence: u32,
    pub stories: Vec<Story>,
    pub epics: Vec<Epic>,
}

impl std::fmt::Display for Status {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            Status::Open => "Open",
            Status::Closed => "Closed",
            Status::Resolved => "Resolved",
            Status::InProgress => "InProgress",
        };
        f.write_str(s)
    }
}

impl Epic {
    pub fn row(&self) -> Vec<Cell> {
        vec![
            Cell::new(self.id),
            Cell::new(&self.name),
            Cell::new(&self.description),
            Cell::new(&self.status.to_string()),
        ]
    }
}
impl Story {
    pub fn row(&self) -> Vec<Cell> {
        vec![
            Cell::new(&self.id),
            Cell::new(&self.name),
            Cell::new(&self.description),
            Cell::new(&self.status.to_string()),
            Cell::new(&self.epic_id),
        ]
    }
}

impl Database {
    // load the db into memory; a missing file means a fresh, empty db
    pub fn from_file(path: &str) -> Result<Database> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(e) => return Err(e).context("couldn't read db file"),
        };

        if text.trim().is_empty() {
            return Ok(Database::default());
        }
        serde_json::from_str(&text).context("db file isn't valid JSON")
    }

    pub fn save_to_file(&self, path: &str) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json).context("couldn't write db file")
    }

    // next unique id, shared by epics and stories
    pub fn get_id(&mut self) -> u32 {
        self.sequence += 1;
        self.sequence
    }

    // create: store it, return the id
    pub fn create_epic(&mut self, name: String, description: String) -> u32 {
        let id = self.get_id();
        self.epics.push(Epic {
            id,
            name,
            description,
            status: Status::Open,
        });
        id
    }

    pub fn create_story(&mut self, name: String, description: String, epic_id: u32) -> Result<u32> {
        self.get_epic(epic_id)?; // epic_id is a foreign key, so check it exists
        let id = self.get_id();
        self.stories.push(Story {
            id,
            name,
            description,
            epic_id,
            status: Status::Open,
        });
        Ok(id)
    }

    // read: borrow
    pub fn get_epic(&self, id: u32) -> Result<&Epic> {
        self.epics
            .iter()
            .find(|e| e.id == id)
            .context("Epic wasn't found")
    }
    pub fn get_story(&self, id: u32) -> Result<&Story> {
        self.stories
            .iter()
            .find(|s| s.id == id)
            .context("Story wasn't found")
    }

    // update: &mut access into the Vec
    pub fn get_story_mut(&mut self, id: u32) -> Result<&mut Story> {
        self.stories
            .iter_mut()
            .find(|s| s.id == id)
            .context("Story wasn't found")
    }
    pub fn get_epic_mut(&mut self, id: u32) -> Result<&mut Epic> {
        self.epics
            .iter_mut()
            .find(|e| e.id == id)
            .context("Epic wasn't found")
    }

    // delete
    pub fn delete_story(&mut self, id: u32) -> Result<()> {
        let i = self
            .stories
            .iter()
            .position(|s| s.id == id)
            .context("Story wasn't found")?;
        self.stories.remove(i);
        Ok(())
    }
    pub fn delete_epic(&mut self, id: u32) -> Result<()> {
        let i = self
            .epics
            .iter()
            .position(|e| e.id == id)
            .context("Epic wasn't found")?;
        self.epics.remove(i);
        self.stories.retain(|s| s.epic_id != id); // cascade; you could bail if stories exist instead
        Ok(())
    }
}
