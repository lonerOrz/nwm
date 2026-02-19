//! NWM - A tiling window manager for River Wayland compositor

use clap::Parser;
use nwm::compositor::Compositor;
use nwm::config::Config;

#[derive(Parser, Debug)]
#[command(name = "nwm")]
#[command(author = "Your Name")]
#[command(version = "0.1.0")]
#[command(about = "A tiling window manager for River Wayland compositor", long_about = None)]
struct Args {
    /// Configuration file path
    #[arg(short = 'c', long = "config", value_name = "FILE")]
    config: Option<String>,

    /// Log level (off, error, warn, info, debug, trace)
    #[arg(short = 'v', long = "verbose", value_name = "LEVEL", num_args = 0..=1, default_missing_value = "debug")]
    verbose: Option<String>,
}

fn main() {
    let args = Args::parse();

    // Set up logging
    if let Some(level) = args.verbose {
        std::env::set_var("RUST_LOG", format!("nwm={}", level));
    }
    env_logger::init();

    log::info!("NWM starting...");

    // Load configuration
    let config_path = args.config.map(std::path::PathBuf::from);
    let config = Config::load(config_path);
    log::info!("Loaded config: {:?}", config.layouts);

    let mut compositor = Compositor::new(config);

    log::info!(
        "Compositor initialized with {} layouts",
        compositor.layouts.len()
    );

    #[cfg(feature = "wayland")]
    {
        if let Err(e) = run_wayland(&mut compositor) {
            log::error!("Failed to run wayland: {}", e);
            std::process::exit(1);
        }
    }

    #[cfg(not(feature = "wayland"))]
    {
        log::info!("Running in headless mode");
    }

    log::info!("NWM exited");
}

#[cfg(feature = "wayland")]
fn run_wayland(compositor: &mut Compositor) -> anyhow::Result<()> {
    use nwm::wayland::connection::ConnectionHandle;

    log::info!("Connecting to Wayland compositor...");

    let mut connection = ConnectionHandle::new()?;

    log::info!("Connected to Wayland");

    connection.run(compositor.clone())?;

    Ok(())
}
