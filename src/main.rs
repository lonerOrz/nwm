//! NWM - A tiling window manager for River Wayland compositor

use nwm::compositor::Compositor;
use nwm::config::Config;

fn main() {
    env_logger::init();
    log::info!("NWM starting...");

    let config = Config::load(None);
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
