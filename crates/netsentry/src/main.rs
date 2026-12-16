mod config;
mod wiring;

use anyhow::Result;

use config::Config;

fn main() -> Result<()> {
    let config = Config::load();
    let tick_rate = config.tick_rate();
    let theme = config.ui.theme.clone();

    let provider = wiring::build(&config);
    netsentry_tui::run(provider, tick_rate, &theme)?;
    Ok(())
}
