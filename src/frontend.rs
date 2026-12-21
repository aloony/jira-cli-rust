use crate::db::*;
use anyhow::{Context, Result};
use comfy_table::*;
use dialoguer::Input;
use std::io::{self, Write};

#[derive(Debug)]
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
        loop {
            match self.state {
                State::EpicReadAll => self.epic_read_all()?,
                _ => {
                    todo!()
                }
            }

            self.update_state()?;
        }
    }

    fn update_state(&mut self) -> Result<()> {
        let input: String = Input::new().with_prompt("Enter action: ").interact_text()?;
        match input.as_str() {
            "q" => self.state = State::Quit,
            _ => self.state = State::EpicReadAll,
        }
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
        Ok(())
    }
}
