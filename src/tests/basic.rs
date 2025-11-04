use stock_exchange_dst::exchange::order::Order;
use stock_exchange_dst::exchange::order::Side;
use stock_exchange_dst::exchange::state::ExchangeState;
use stock_exchange_dst::exchange::matching_engine::MatchingEngine;
use stock_exchange_dst::utils::logger::Logger;
use std::fs;

#[test]
fn deterministic_repeatability() {
    // Prepare two runs and compare state_signature
    let mut state1 = ExchangeState::new();
    state1.create_account(1, 1_000_000.0, 1000);
    state1.create_account(2, 1_000_000.0, 1000);

    let mut state2 = ExchangeState::new();
    state2.create_account(1, 1_000_000.0, 1000);
    state2.create_account(2, 1_000_000.0, 1000);

    // Create dummy log files for logger
    let _ = fs::create_dir_all("target/test_logs");
    let mut logger1 = Logger::new("target/test_logs/trades1.csv", "target/test_logs/snap1.csv").unwrap();
    let mut logger2 = Logger::new("target/test_logs/trades2.csv", "target/test_logs/snap2.csv").unwrap();

    let mut engine1 = MatchingEngine::new(&mut state1, &mut logger1);
    let mut engine2 = MatchingEngine::new(&mut state2, &mut logger2);

    // Same sequence of orders
    let orders = vec![
        Order::limit(1, Side::Buy, 100.0, 10, 1),
        Order::limit(2, Side::Sell, 100.0, 10, 2),
    ];

    for o in orders.clone() {
        engine1.process_order(o.clone());
        engine1.flush_matches();
    }
    for o in orders {
        engine2.process_order(o);
        engine2.flush_matches();
    }

    assert_eq!(state1.state_signature(), state2.state_signature());
}
