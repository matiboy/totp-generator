mod config;
mod logging;
mod output;
mod qr;
mod state;
mod totp;

use clap::Parser;
use config::configuration::Mode;
use config::{configuration::Args, secrets::ConfigFile};

#[cfg(feature = "onetime")]
use output::onetime::one_time_mode;

#[cfg(feature = "http")]
use output::web::server::start_server;

#[cfg(feature = "cli")]
use output::cui::console::start_console_ui;

#[cfg(feature = "configure")]
use qr::prompt::generate_configuration;

#[cfg(feature = "list")]
use output::list::ui as list_ui;

use state::State;

#[actix_web::main]
async fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    // Need to keep reference to _log otherwise lose the log file
    let _log = logging::setup_tracing(&args.log_file, args.std_err);
    match args.mode {
        Mode::OneTime { target, secrets } => {
            #[cfg(feature = "onetime")]
            {
                let mut secrets_cf = ConfigFile::new(secrets.clone());
                let o = one_time_mode(&mut secrets_cf, &target).await?;
                tracing::info!("One time mode outcome: {o}");
                println!("{o}");
                Ok(())
            }
            #[cfg(not(feature = "onetime"))]
            {
                tracing::warn!(
                    "One-time mode is not enabled in this build. Please enable the 'onetime' feature to use it."
                );
                eprintln!(
                    "One-time mode is not enabled in this build. Please enable the 'onetime' feature to use it."
                );
                Err(anyhow::anyhow!(
                    "One-time mode is not enabled in this build. Please enable the 'onetime' feature to use it."
                ))
            }
        }
        Mode::Http {
            secrets,
            bind,
            port,
        } => {
            #[cfg(feature = "http")]
            {
                tracing::info!("Launching HTTP server at {}:{}", bind, port);
                start_server(bind, port, secrets,).await
            }
            #[cfg(not(feature = "http"))]
            {
                let _ = (secrets, bind, port); // This is to avoid unused variable warnings
                tracing::warn!(
                    "HTTP server is not enabled in this build. Please enable the 'http' feature to use it."
                );
                Err(anyhow::anyhow!(
                    "HTTP server is not enabled in this build. Please enable the 'http' feature to use it."
                ))
            }
        }
        Mode::List { secrets, show_entries } => {
            #[cfg(feature = "list")]
            {
                list_ui::start_ui(secrets).await
            }
            #[cfg(not(feature = "list"))]
            {
                let _ = (secrets, show_entries); // This is to avoid unused variable warnings
                tracing::warn!(
                    "List mode is not enabled in this build. Please enable the 'list' feature to use it."
                );
                Err(anyhow::anyhow!(
                    "List mode is not enabled in this build. Please enable the 'list' feature to use it."
                ))
            }
        }
        Mode::Interface {
            secrets,
            countdown,
            lock_after,
            password,
            number_style,
        } => {
            #[cfg(feature = "cli")]
            {
                let secrets = ConfigFile::new(secrets);
                // Default to console UI
                let state = State::default(secrets, password, lock_after, number_style, countdown);
                start_console_ui(state).await
            }
            #[cfg(not(feature = "cli"))]
            {
                let _ = (secrets, countdown, lock_after, password, number_style); // This is to avoid unused variable warnings
                tracing::warn!(
                        "Console UI is not enabled in this build. Please enable the 'cli' feature to use it."
                    );
                Err(anyhow::anyhow!(
                        "Console UI is not enabled in this build. Please enable the 'cli' feature to use it."
                    ))
            }
        }
        Mode::Configure {
            from_image,
            prompt,
            origin,
            use_zbar,
        } => {
            #[cfg(feature = "configure")]
            {
                generate_configuration(from_image, prompt, origin, use_zbar).await
            }
            #[cfg(not(feature = "configure"))]
            {
                let _ = (from_image, prompt, origin, use_zbar); // This is to avoid unused
                                                                // variable warnings
                tracing::warn!(
                    "Configuration mode is not enabled in this build. Please enable the 'configure' feature to use it."
                );
                Err(anyhow::anyhow!(
                    "Configuration mode is not enabled in this build. Please enable the 'configure' feature to use it."
                ))
            }
        }
    }
}
