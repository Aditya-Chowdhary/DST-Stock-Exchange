mod exchange;
mod simulation;
mod utils;

use exchange::{matching_engine::MatchingEngine, state::ExchangeState};
use simulation::{generator::TraderGenerator, scheduler::Scheduler};
use std::fs;
use utils::logger::Logger;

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
    let config = SimulationConfig::default();

    fs::create_dir_all("logs")?;

    // Initialize exchange state and accounts
    let mut state = ExchangeState::new();
    for id in 1..=config.num_traders {
        state.create_account(id, config.initial_cash, config.initial_stock);
    }

    // Logger and engine
    let mut logger = Logger::new(config.trades_log, config.snapshot_log)?;
    let mut engine = MatchingEngine::new(&mut state, &mut logger);

    // Create deterministic trader generator
    let mut generator = TraderGenerator::new(config.seed, config.num_traders);
    let events = generator.generate_and_log_events(config.num_events, config.event_log);

    // Run deterministic simulation
    let mut scheduler = Scheduler::new(engine, config.seed, config.event_log)?;
    scheduler.run(events?);

    // Print results
    scheduler.engine.state.order_book.pretty_print();
    scheduler.engine.state.print_accounts();

    Ok(())
}
