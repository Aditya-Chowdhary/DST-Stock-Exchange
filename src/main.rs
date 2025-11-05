mod config;
mod exchange;
mod simulation;
mod utils;

use clap::Parser;
use config::Config;

use exchange::{matching_engine::MatchingEngine, state::ExchangeState};
use simulation::{generator::TraderGenerator, scheduler::Scheduler};
use std::fs;
use utils::{logger::Logger, plotter::plot_metrics};

struct SimulationConfig {
    seed: u64,
    num_traders: u64,
    num_events: usize,
    initial_cash: f64,
    initial_stock: u32,
    trades_log: &'static str,
    snapshot_log: &'static str,
    event_log: &'static str,
}

impl Default for SimulationConfig {
    fn default() -> Self {
        SimulationConfig {
            seed: 42,
            num_traders: 10,
            num_events: 200,
            initial_cash: 1_000_000.0,
            initial_stock: 1000,
            trades_log: "logs/trades.csv",
            snapshot_log: "logs/snapshots.csv",
            event_log: "logs/events.csv",
        }
    }
}

fn main() -> anyhow::Result<()> {
    let mut config = Config::parse();
    config.resolve_mode_defaults();
    config.summary();

    fs::create_dir_all(&config.log_dir)?;
    let trades_log = format!("{}/trades.csv", config.log_dir);
    let snapshot_log = format!("{}/snapshots.csv", config.log_dir);
    let event_log = format!("{}/events.csv", config.log_dir);
    let metric_log = format!("{}/metrics.csv", config.log_dir);
    let plot_output = format!("{}/metrics.png", config.log_dir);

    // Initialize exchange state and accounts
    let mut state = ExchangeState::new();
    for id in 1..=config.num_traders {
        state.create_account(id, config.initial_cash, config.initial_stock);
    }

    // Logger and engine
    let mut logger = Logger::new(&trades_log, &snapshot_log)?;
    let engine = MatchingEngine::new(&mut state, &mut logger);

    // Create deterministic trader generator
    let mut generator = TraderGenerator::new(config.seed, config.num_traders);
    let events = generator.generate_and_log_events(config.num_events, &event_log);

    // Run deterministic simulation
    let mut scheduler = Scheduler::new(
        engine,
        config.seed,
        &event_log,
        config.p_drop.unwrap_or(0.0),
        config.p_duplicate.unwrap_or(0.0),
        config.p_freeze.unwrap_or(0.0),
        config.freeze_duration.unwrap_or(0),
        &metric_log,
    )?;
    scheduler.run(events?);

    // Print results
    scheduler.engine.state.order_book.pretty_print();
    scheduler.engine.state.print_accounts();

    plot_metrics(&metric_log, &plot_output)?;
    println!("Metrics plot saved to {}", plot_output);

    Ok(())
}
