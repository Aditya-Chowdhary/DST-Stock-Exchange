mod exchange;
mod utils;

use exchange::{matching_engine::MatchingEngine, order::Order, order::Side, state::ExchangeState};
use std::fs;
use utils::logger::Logger;

fn main() -> anyhow::Result<()> {
    // Create logs directory
    fs::create_dir_all("logs")?;

    // Initialize exchange state with two sample accounts
    let mut state = ExchangeState::new();
    state.create_account(1, 1_000_000.0, 1000);
    state.create_account(2, 1_000_000.0, 1000);
    state.create_account(3, 1_000_000.0, 1000);

    // Logger
    let mut logger = Logger::new("logs/simulation_trades.csv", "logs/simulation_snapshot.csv")?;

    // Matching engine
    let mut engine = MatchingEngine::new(&mut state, &mut logger);

    // Deterministic test orders (hardcoded order of events)
    // Note: timestamps are simulated monotonically
    let time = 1u64;

    // Normal trading warmup
    let orders = vec![
        Order::limit(1, Side::Buy, 100.0, 10, time),
        Order::limit(2, Side::Sell, 101.0, 8, time + 1),
        Order::limit(3, Side::Buy, 101.0, 5, time + 2),
        Order::limit(2, Side::Sell, 100.0, 7, time + 3),
    ];

    for o in orders {
        engine.process_order(o);
        engine.flush_matches(); // process matching immediately
    }

    // Print final summary
    println!("Final order book:");
    engine.state.order_book.pretty_print();

    println!("Trades executed:");
    for t in &engine.state.trades {
        println!("{:?}", t);
    }

    engine.state.print_accounts();

    Ok(())
}
