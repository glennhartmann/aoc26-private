mod days;
mod dijkstra;

use clap::Parser;

/// Advent of Code 2026
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Use the example io files instead of the regular ones.
    #[arg(short, long, default_value_t = false, num_args = 0..=1, default_missing_value = "true", require_equals = true)]
    example: bool,

    /// The day to run.
    day: u8,
}

fn main() {
    let cli = Cli::parse();
    days::run(cli.day, cli.example);
}
