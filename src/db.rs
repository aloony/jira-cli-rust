use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
enum Status {
    Open,
    InProgress,
    Resolved,
    Closed,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Story {
    id: u32,
    name: String,
    description: String,
    status: Status,
    epic_id: u32,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct Epic {
    id: u32,
    name: String,
    description: String,
    status: Status,
}

#[derive(Debug, Default, Serialize, Deserialize, Clone)]
struct Database {
    sequence: u32,
    stories: Vec<Story>,
    epics: Vec<Epic>,
}

impl Database {
    // load the db into memory; a missing file means a fresh, empty db
    fn from_file(path: &str) -> Result<Database> {
        let text = std::fs::read_to_string(path)?;
        let db = serde_json::from_str(&text)?;
        Ok(db)
    }

    fn save_to_file(&self, path: &str) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json).context("couldn't write db file")
    }

    // next unique id, shared by epics and stories
    fn get_id(&mut self) -> u32 {
        self.sequence += 1;
        self.sequence
    }

    // create: store it, return the id
    fn create_epic(&mut self, name: String, description: String) -> u32 {
        let id = self.get_id();
        self.epics.push(Epic {
            id,
            name,
            description,
            status: Status::Open,
        });
        id
    }

    fn create_story(&mut self, name: String, description: String, epic_id: u32) -> Result<u32> {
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
    fn get_epic(&self, id: u32) -> Result<&Epic> {
        self.epics
            .iter()
            .find(|e| e.id == id)
            .context("Epic wasn't found")
    }
    fn get_story(&self, id: u32) -> Result<&Story> {
        self.stories
            .iter()
            .find(|s| s.id == id)
            .context("Story wasn't found")
    }
    fn epics(&self) -> &[Epic] {
        &self.epics
    }
    fn stories(&self) -> &[Story] {
        &self.stories
    }

    // update: &mut access into the Vec
    fn get_story_mut(&mut self, id: u32) -> Result<&mut Story> {
        self.stories
            .iter_mut()
            .find(|s| s.id == id)
            .context("Story wasn't found")
    }
    fn get_epic_mut(&mut self, id: u32) -> Result<&mut Epic> {
        self.epics
            .iter_mut()
            .find(|e| e.id == id)
            .context("Epic wasn't found")
    }

    // delete
    fn delete_story(&mut self, id: u32) -> Result<()> {
        let i = self
            .stories
            .iter()
            .position(|s| s.id == id)
            .context("Story wasn't found")?;
        self.stories.remove(i);
        Ok(())
    }
    fn delete_epic(&mut self, id: u32) -> Result<()> {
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
