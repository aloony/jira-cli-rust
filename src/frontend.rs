use crate::db::*;
use anyhow::{Context, Result};
use comfy_table::*;
use dialoguer::{Input, Select};

const MENU: &[(&str, &str, State)] = &[
    ("epics", "all epics", State::EpicReadAll),
    ("e", "one epic", State::EpicRead),
    ("ce", "create epic", State::EpicCreate),
    ("che", "change epic status", State::EpicChange),
    ("de", "delete epic", State::EpicDelete),
    ("stories", "all stories", State::StoryReadAll),
    ("s", "one story", State::StoryRead),
    ("cs", "create story", State::StoryCreate),
    ("chs", "change story status", State::StoryChange),
    ("ds", "delete story", State::StoryDelete),
    ("q", "quit", State::Quit),
];

#[derive(Debug, Copy, Clone)]
pub enum State {
    EpicReadAll,
    EpicRead,
    EpicCreate,
    EpicChange,
    EpicDelete,

    StoryReadAll,
    StoryRead,
    StoryCreate,
    StoryChange,
    StoryDelete,

    Quit,
}

#[derive(Debug)]
pub struct Frontend {
    pub state: State,
    pub db: Database,
}

impl Frontend {
    pub fn new() -> Result<Self> {
        Ok(Self {
            state: State::EpicReadAll,
            db: Database::from_file("db.json")?,
        })
    }

    pub fn run(&mut self) -> Result<()> {
        console::Term::stdout().clear_screen()?;
        loop {
            match self.state {
                State::EpicReadAll => self.epic_read_all()?,
                State::EpicRead => self.read_epic()?,
                State::EpicCreate => self.create_epic()?,
                State::EpicChange => self.change_epic()?,
                State::EpicDelete => self.delete_epic()?,

                State::StoryReadAll => self.story_read_all()?,
                State::StoryRead => self.read_story()?,
                State::StoryCreate => self.create_story()?,
                State::StoryChange => self.change_story()?,
                State::StoryDelete => self.delete_story()?,

                State::Quit => self.quit(),
            }

            println!("");
            self.input_user()?;
            console::Term::stdout().clear_screen()?;
        }
    }

    fn quit(&self) {
        std::process::exit(0);
    }

    fn create_epic(&mut self) -> Result<()> {
        let name: String = Input::new().with_prompt("Name").interact_text()?;
        let description: String = Input::new().with_prompt("Description").interact_text()?;

        self.db.create_epic(name, description);
        self.save()
    }

    fn create_story(&mut self) -> Result<()> {
        if self.db.epics.is_empty() {
            println!("Error: no epics exist to assign the story to");
            return Ok(());
        }

        let name: String = Input::new().with_prompt("Name").interact_text()?;
        let description: String = Input::new().with_prompt("Description").interact_text()?;
        let epic_labels: Vec<String> = self
            .db
            .epics
            .iter()
            .map(|e| format!("#{} {}", e.id, e.name))
            .collect();
        let epic_index = Select::new()
            .with_prompt("Epic")
            .items(&epic_labels)
            .interact()?;
        let epic_id = self.db.epics[epic_index].id;

        self.db.create_story(name, description, epic_id)?;
        self.save()
    }

    fn input_user(&mut self) -> Result<()> {
        let prompt = MENU
            .iter()
            .map(|(key, label, _)| format!("[{key}] {label}"))
            .collect::<Vec<_>>()
            .join(" | ");

        let input: String = Input::new().with_prompt(prompt).interact_text()?;

        self.state = MENU
            .iter()
            .find(|(key, ..)| *key == input)
            .map(|(_, _, state)| *state)
            .unwrap_or(State::EpicReadAll);
        Ok(())
    }

    fn epic_read_all(&self) -> Result<()> {
        let mut table = Table::new();
        let rows: Vec<Vec<Cell>> = self
            .db
            .epics
            .iter()
            .cloned()
            .map(|epic| epic.row())
            .collect();
        table
            .set_header(vec!["Id", "Name", "Description", "Status"])
            .add_rows(rows);
        Self::print_titled("EPICS", &table);
        Ok(())
    }

    fn read_epic(&self) -> Result<()> {
        if self.db.epics.is_empty() {
            println!("Error: no epics exist");
            return Ok(());
        }

        let epic_labels: Vec<String> = self
            .db
            .epics
            .iter()
            .map(|e| format!("#{} {}", e.id, e.name))
            .collect();
        let epic_index = Select::new()
            .with_prompt("Epic")
            .items(&epic_labels)
            .interact()?;
        let epic = &self.db.epics[epic_index];

        let mut table = Table::new();
        table
            .set_header(vec!["Id", "Name", "Description", "Status"])
            .add_row(epic.row());
        println!("{table}");
        println!("\n");

        let rows: Vec<Vec<Cell>> = self
            .db
            .stories
            .iter()
            .filter(|s| s.epic_id == epic.id)
            .map(|s| s.row())
            .collect();
        let mut stories = Table::new();
        stories
            .set_header(vec!["Id", "Name", "Description", "Status", "Epic Id"])
            .add_rows(rows);
        Self::print_titled("STORIES", &stories);
        Ok(())
    }

    fn read_story(&self) -> Result<()> {
        if self.db.stories.is_empty() {
            println!("Error: no storys exist");
            return Ok(());
        }

        let story_labels: Vec<String> = self
            .db
            .stories
            .iter()
            .map(|s| format!("#{} {}", s.id, s.name))
            .collect();
        let story_index = Select::new()
            .with_prompt("Story")
            .items(&story_labels)
            .interact()?;
        let story = &self.db.stories[story_index];

        let mut table = Table::new();
        table
            .set_header(vec!["Id", "Name", "Description", "Status", "Epic Id"])
            .add_row(story.row());
        println!("{table}");
        Ok(())
    }

    fn story_read_all(&self) -> Result<()> {
        let mut table = Table::new();
        let rows: Vec<Vec<Cell>> = self
            .db
            .stories
            .iter()
            .cloned()
            .map(|story| story.row())
            .collect();
        table
            .set_header(vec!["Id", "Name", "Description", "Epic Id", "Status"])
            .add_rows(rows);
        Self::print_titled("STORIES", &table);
        Ok(())
    }

    fn print_titled(title: &str, table: &Table) {
        let table = table.to_string();
        let width = table.lines().next().map_or(0, |l| l.chars().count());
        let label = format!(" {title} ");
        let dashes = width.saturating_sub(label.chars().count());
        let left = dashes / 2;
        println!("{}{label}{}", "-".repeat(left), "-".repeat(dashes - left));
        println!("{table}");
    }

    fn pick_status() -> Result<Status> {
        let index = Select::new()
            .with_prompt("New status")
            .items(&STATUSES)
            .interact()?;
        Ok(STATUSES[index].clone())
    }

    fn change_epic(&mut self) -> Result<()> {
        if self.db.epics.is_empty() {
            println!("Error: no epics exist");
            return Ok(());
        }

        let epic_labels: Vec<String> = self
            .db
            .epics
            .iter()
            .map(|e| format!("#{} {} [{}]", e.id, e.name, e.status))
            .collect();
        let epic_index = Select::new()
            .with_prompt("Epic to change")
            .items(&epic_labels)
            .interact()?;
        let epic_id = self.db.epics[epic_index].id;

        self.db.get_epic_mut(epic_id)?.status = Self::pick_status()?;
        self.save()
    }

    fn change_story(&mut self) -> Result<()> {
        if self.db.stories.is_empty() {
            println!("Error: no stories exist");
            return Ok(());
        }

        let story_labels: Vec<String> = self
            .db
            .stories
            .iter()
            .map(|s| format!("#{} {} [{}]", s.id, s.name, s.status))
            .collect();
        let story_index = Select::new()
            .with_prompt("Story to change")
            .items(&story_labels)
            .interact()?;
        let story_id = self.db.stories[story_index].id;

        self.db.get_story_mut(story_id)?.status = Self::pick_status()?;
        self.save()
    }

    fn save(&self) -> Result<()> {
        self.db.save_to_file("db.json")?;
        Ok(())
    }

    fn delete_epic(&mut self) -> Result<()> {
        if self.db.epics.is_empty() {
            println!("Error: no epics exist");
            return Ok(());
        }

        let epic_labels: Vec<String> = self
            .db
            .epics
            .iter()
            .map(|e| format!("#{} {}", e.id, e.name))
            .collect();
        let epic_index = Select::new()
            .with_prompt("Epic to delete")
            .items(&epic_labels)
            .interact()?;
        let epic_id = self.db.epics[epic_index].id;

        self.db.delete_epic(epic_id)?;
        self.save()
    }

    fn delete_story(&mut self) -> Result<()> {
        if self.db.stories.is_empty() {
            println!("Error: no stories exist");
            return Ok(());
        }

        let story_labels: Vec<String> = self
            .db
            .stories
            .iter()
            .map(|e| format!("#{} {}", e.id, e.name))
            .collect();
        let story_index = Select::new()
            .with_prompt("Story to delete")
            .items(&story_labels)
            .interact()?;
        let story_id = self.db.stories[story_index].id;

        self.db.delete_story(story_id)?;
        self.save()
    }
}
