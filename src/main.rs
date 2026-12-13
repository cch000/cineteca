use cineteca_tui::app::App;
use std::{env, error::Error, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    match env::args().nth(1).as_deref().unwrap_or(".") {
        "-h" | "--help" => {
            println!("Usage: cineteca [path] #defaults to current dir");
        }
        input => {
            App::run(&PathBuf::from(input).canonicalize()?);
        }
    }
    Ok(())
}
