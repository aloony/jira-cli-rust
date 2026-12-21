mod db;
mod frontend;

use anyhow::Result;
use frontend::Frontend;

fn main() -> Result<()> {
    let mut frontend = Frontend::new()?;
    frontend.run()?;

    unreachable!();
}
