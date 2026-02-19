//! Application launcher

use std::process::Command;

pub struct ApplicationLauncher;

impl ApplicationLauncher {
    pub fn new() -> Self {
        Self
    }

    pub fn launch(&self, app: &str) {
        log::info!("Launching application: {}", app);

        let result = Command::new("sh").arg("-c").arg(app).spawn();

        match result {
            Ok(_) => log::info!("Launched: {}", app),
            Err(e) => log::error!("Failed to launch {}: {}", app, e),
        }
    }

    pub fn launch_terminal(&self, terminal: &str, app: Option<&str>) {
        let cmd = match app {
            Some(a) => format!("{} -e {}", terminal, a),
            None => terminal.to_string(),
        };

        self.launch(&cmd);
    }

    pub fn spawn(&self, program: &str, args: &[&str]) {
        let result = Command::new(program).args(args).spawn();

        match result {
            Ok(_) => log::info!("Spawned: {} {:?}", program, args),
            Err(e) => log::error!("Failed to spawn {}: {}", program, e),
        }
    }
}

impl Default for ApplicationLauncher {
    fn default() -> Self {
        Self::new()
    }
}
