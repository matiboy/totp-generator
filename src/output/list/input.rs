use std::borrow::Cow;

use crate::ConfigFile;

use crate::totp::Totp;

pub async fn handle_input(input: &str, secrets: &ConfigFile) -> anyhow::Result<()> {
    match input {
        "?" => {
            println!("Available commands:");
            println!("  Ctrl-C - quit");
            println!("  l - list all secrets");
            println!("  ? - show this help");
            println!("  n - Generate TOTP for the n-th secret (1-indexed)");
            println!("  somehandle - Generate TOTP for the secret with the given handle");
            Ok(())
        },
        "l" => {
            let (_, secrets) = secrets.load().await?;
            if secrets.is_empty() {
                Err(anyhow::anyhow!("No secrets found."))
            } else {
                println!("List of secrets:");
                for (i, s) in secrets.iter().enumerate() {
                    let h = match s.handle.as_str() {
                        "" => "".to_owned(),
                        x => format!("({x})"),
                    };
                    let i = i + 1; // 1-indexed
                    let line = format!("{i}. {} {h}", s.name);
                    println!("{}", line);
                }
                Ok(())
            }
        }
        arg if arg.starts_with(":") => {
            Err(anyhow::anyhow!("Invalid command. Commands should not start with ':'"))
        }
        arg => {
            let (_, secrets) = secrets.load().await?;
            let arg = if let Ok(s) = arg.parse::<usize>() {
                tracing::debug!("Index found");
                let s = s.checked_sub(1).ok_or(anyhow::anyhow!("Invalid number"))?;
                Cow::Owned(s.to_string())
            } else {
                Cow::Borrowed(arg)
            };

            let totp = ConfigFile::get_secret(&secrets, &arg).map(|entry| Totp::new(&entry.secret, entry.timestep, entry.digits))?;
            // Because index is actually 0-based, we need to parse here instead of within
            // get_secret
            let valid_in_seconds = totp.valid_duration();
            println!("{}\nValid for {}s", totp.token, valid_in_seconds);
            Ok(())
        }
    }
}
