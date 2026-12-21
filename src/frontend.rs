use crate::db::*;
use anyhow::{Context, Result, bail};
use comfy_table::*;
use dialoguer::{Input, Select};
use std::io::{self, Write};

const MENU: &[(&str, &str, State)] = &[
    ("epics", "all epics", State::EpicReadAll),
    ("e", "one epic", State::EpicRead),
    ("ce", "create epic", State::EpicCreate),
    // EpicChange,
    // EpicDelete,
    //
    ("stories", "all stories", State::StoryReadAll),
    ("s", "one story", State::StoryRead),
    ("cs", "create story", State::StoryCreate),
    // StoryChange,
    // StoryDelete,
    //
    ("save", "save", State::Save),
    // Return,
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

    Save,
    Return,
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
                State::EpicCreate => self.epic_create()?,
                State::EpicChange => todo!(),
                State::EpicDelete => todo!(),

                State::StoryReadAll => self.story_read_all()?,
                State::StoryRead => self.read_story()?,
                State::StoryCreate => self.story_create()?,
                State::StoryChange => todo!(),
                State::StoryDelete => todo!(),

                State::Save => self.save()?,
                State::Return => todo!(),
                State::Quit => self.quit(),
            }

            self.input_user()?;
            console::Term::stdout().clear_screen()?;
        }
    }

    fn quit(&self) {
        std::process::exit(0);
    }

    fn epic_create(&mut self) -> Result<()> {
        let name: String = Input::new().with_prompt("Name").interact_text()?;
        let description: String = Input::new().with_prompt("Description").interact_text()?;

        self.db.create_epic(name, description);
        Ok(())
    }

    fn story_create(&mut self) -> Result<()> {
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
        Ok(())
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
        println!("{table}");
        Ok(())
    }

    fn read_epic(&self) -> Result<()> {
        // FIX: currently, entering asd as epic_id restarts the prompt
        // but entering non-existing index exits the current state
        let epic_id: u32 = Input::new().with_prompt("Enter epic id").interact_text()?;
        let epic = self.db.epics.iter().find(|e| e.id == epic_id);

        if let Some(epic) = epic {
            let mut table = Table::new();
            table
                .set_header(vec!["Id", "Name", "Description", "Status"])
                .add_row(epic.row());
            println!("{table}");
        } else {
            println!("Error: epic wasnt found")
        }
        Ok(())
    }

    fn read_story(&self) -> Result<()> {
        let story_id: u32 = Input::new().with_prompt("Enter story id").interact_text()?;
        let story = self.db.stories.iter().find(|s| s.id == story_id);

        if let Some(story) = story {
            let mut table = Table::new();
            table
                .set_header(vec!["Id", "Name", "Description", "Epic Id", "Status"])
                .add_row(story.row());
            println!("{table}");
        } else {
            println!("Error: story wasnt found")
        }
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
        println!("{table}");
        Ok(())
    }

    fn save(&self) -> Result<()> {
        self.db.save_to_file("db.json")?;
        println!("Saved!");
        Ok(())
    }
}
