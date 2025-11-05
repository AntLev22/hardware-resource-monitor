mod metrics;
mod tui;

use clap::Parser;

#[derive(Parser, Debug)]
struct Args {
    /// Refresh interval in ms
    #[arg(long, default_value_t = 500)]
    interval_ms: u64,
    /// History length (samples)
    #[arg(long, default_value_t = 120)]
    history: usize,
}

fn main() -> anyhow::Result<()> {
    // restore terminal on panic
    std::panic::set_hook(Box::new(|info| {
        let _ = crossterm::terminal::disable_raw_mode();
        let _ = crossterm::execute!(
            std::io::stdout(),
            crossterm::terminal::LeaveAlternateScreen
        );
        eprintln!("Unexpected error: {info}");
    }));

    let args = Args::parse();
    tui::run_with(args.interval_ms, args.history)
}