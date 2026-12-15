mod wiring;

use std::time::Duration;

use anyhow::Result;

const TICK_RATE: Duration = Duration::from_secs(1);
const HISTORY_SIZE: usize = 120;

fn main() -> Result<()> {
    let provider = wiring::build(HISTORY_SIZE);
    netsentry_tui::run(provider, TICK_RATE)?;
    Ok(())
}
