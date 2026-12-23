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

// The tests were fully written by ai because i was too lazy to write them, my apologies.
// But, i've looked through them and believe I could've done the same, it would've just taken me quite a bit of time.
#[cfg(test)]
mod tests {
    use super::*;

    fn db_with_epic_and_story() -> (Database, u32, u32) {
        let mut db = Database::default();
        let epic_id = db.create_epic("epic".to_owned(), "desc".to_owned());
        let story_id = db
            .create_story("story".to_owned(), "desc".to_owned(), epic_id)
            .unwrap();
        (db, epic_id, story_id)
    }

    fn temp_path(name: &str) -> String {
        std::env::temp_dir()
            .join(format!("jira-cli-{}-{name}.json", std::process::id()))
            .to_string_lossy()
            .into_owned()
    }

    #[test]
    fn create_epic_should_work() {
        let mut db = Database::default();

        let id = db.create_epic("name".to_owned(), "desc".to_owned());

        assert_eq!(id, 1);
        assert_eq!(db.sequence, 1);
        let epic = db.get_epic(id).unwrap();
        assert_eq!(epic.name, "name");
        assert_eq!(epic.description, "desc");
        assert_eq!(epic.status.to_string(), "Open");
    }

    #[test]
    fn create_story_should_error_if_invalid_epic_id() {
        let mut db = Database::default();

        let result = db.create_story("".to_owned(), "".to_owned(), 999);

        assert!(result.is_err());
        assert!(db.stories.is_empty());
        assert_eq!(db.sequence, 0);
    }

    #[test]
    fn create_story_should_work() {
        let (db, epic_id, story_id) = db_with_epic_and_story();

        assert_eq!(story_id, 2);
        assert_eq!(db.sequence, 2);
        let story = db.get_story(story_id).unwrap();
        assert_eq!(story.epic_id, epic_id);
        assert_eq!(story.name, "story");
        assert_eq!(story.status.to_string(), "Open");
    }

    #[test]
    fn ids_are_shared_between_epics_and_stories() {
        let (mut db, _, _) = db_with_epic_and_story();

        let second_epic = db.create_epic("".to_owned(), "".to_owned());

        assert_eq!(second_epic, 3);
    }

    #[test]
    fn get_epic_and_story_should_error_if_not_found() {
        let (db, epic_id, story_id) = db_with_epic_and_story();

        assert!(db.get_epic(999).is_err());
        assert!(db.get_story(999).is_err());
        assert!(db.get_epic(story_id).is_err());
        assert!(db.get_story(epic_id).is_err());
    }

    #[test]
    fn delete_epic_should_error_if_invalid_epic_id() {
        let (mut db, _, _) = db_with_epic_and_story();

        assert!(db.delete_epic(999).is_err());
        assert_eq!(db.epics.len(), 1);
        assert_eq!(db.stories.len(), 1);
    }

    #[test]
    fn delete_epic_should_work_and_cascade_to_its_stories() {
        let (mut db, epic_id, story_id) = db_with_epic_and_story();
        let other_epic = db.create_epic("other".to_owned(), "".to_owned());
        let other_story = db
            .create_story("other".to_owned(), "".to_owned(), other_epic)
            .unwrap();

        db.delete_epic(epic_id).unwrap();

        assert!(db.get_epic(epic_id).is_err());
        assert!(db.get_story(story_id).is_err());
        assert!(db.get_epic(other_epic).is_ok());
        assert!(db.get_story(other_story).is_ok());
        assert_eq!(db.sequence, 4);
    }

    #[test]
    fn delete_story_should_error_if_invalid_story_id() {
        let (mut db, _, _) = db_with_epic_and_story();

        assert!(db.delete_story(999).is_err());
        assert_eq!(db.stories.len(), 1);
    }

    #[test]
    fn delete_story_should_work() {
        let (mut db, epic_id, story_id) = db_with_epic_and_story();

        db.delete_story(story_id).unwrap();

        assert!(db.get_story(story_id).is_err());
        assert!(db.get_epic(epic_id).is_ok());
        assert_eq!(db.sequence, 2);
    }

    #[test]
    fn epic_status_should_be_changeable() {
        let (mut db, epic_id, _) = db_with_epic_and_story();

        db.get_epic_mut(epic_id).unwrap().status = Status::Closed;

        assert_eq!(db.get_epic(epic_id).unwrap().status.to_string(), "Closed");
        assert!(db.get_epic_mut(999).is_err());
    }

    #[test]
    fn story_status_should_be_changeable() {
        let (mut db, _, story_id) = db_with_epic_and_story();

        db.get_story_mut(story_id).unwrap().status = Status::Resolved;

        assert_eq!(
            db.get_story(story_id).unwrap().status.to_string(),
            "Resolved"
        );
        assert!(db.get_story_mut(999).is_err());
    }

    #[test]
    fn statuses_should_list_every_status_once() {
        let names: Vec<String> = STATUSES.iter().map(|s| s.to_string()).collect();

        assert_eq!(names, ["Open", "InProgress", "Resolved", "Closed"]);
    }

    #[test]
    fn from_file_should_return_empty_db_if_file_is_missing() {
        let db = Database::from_file(&temp_path("missing")).unwrap();

        assert!(db.epics.is_empty());
        assert!(db.stories.is_empty());
        assert_eq!(db.sequence, 0);
    }

    #[test]
    fn from_file_should_return_empty_db_if_file_is_blank() {
        let path = temp_path("blank");
        std::fs::write(&path, "  \n").unwrap();

        let db = Database::from_file(&path).unwrap();

        std::fs::remove_file(&path).unwrap();
        assert!(db.epics.is_empty());
    }

    #[test]
    fn from_file_should_error_on_invalid_json() {
        let path = temp_path("invalid");
        std::fs::write(&path, "{ not json").unwrap();

        let result = Database::from_file(&path);

        std::fs::remove_file(&path).unwrap();
        assert!(result.is_err());
    }

    #[test]
    fn save_then_load_should_round_trip() {
        let (mut db, epic_id, story_id) = db_with_epic_and_story();
        db.get_story_mut(story_id).unwrap().status = Status::InProgress;
        let path = temp_path("roundtrip");

        db.save_to_file(&path).unwrap();
        let loaded = Database::from_file(&path).unwrap();

        std::fs::remove_file(&path).unwrap();
        assert_eq!(loaded.sequence, db.sequence);
        assert_eq!(loaded.get_epic(epic_id).unwrap().name, "epic");
        let story = loaded.get_story(story_id).unwrap();
        assert_eq!(story.epic_id, epic_id);
        assert_eq!(story.status.to_string(), "InProgress");
    }
}
