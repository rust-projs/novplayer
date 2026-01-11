//! NovPlayer Entry Point

use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

mod app;
mod player;
mod playlist;
mod ui;
mod utils;

fn main() -> iced::Result {
    // Initialize logging
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting NovPlayer v{}", env!("CARGO_PKG_VERSION"));

    // Get command line arguments for initial file
    let args: Vec<String> = std::env::args().collect();
    let initial_file = args.get(1).cloned();

    // Run the application
    app::run(initial_file)
}
