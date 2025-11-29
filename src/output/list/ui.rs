use std::{io::{self, Write}, path::PathBuf};

use crate::{config::secrets::ConfigFile, output::list::input::handle_input, totp::Totp};

pub async fn start_ui(secrets: PathBuf) -> anyhow::Result<()> {
    let secrets = ConfigFile::new(secrets);
    // Loop forever, and prompt for input. If q, break; if l display list of secret entries 
    println!("Welcome to the CLI Secrets Manager!");
    println!("Type '?' for a list of commands");
    loop {
        println!(); 
        print!(":> ");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        std::io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if let Err(e) = handle_input(input, &secrets).await {
            eprintln!("Error: {}", e);
        }
    }
    Ok(())
}
