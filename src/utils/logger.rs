use crate::exchange::order::Trade;
use crate::exchange::state::ExchangeState;
use anyhow::Result;
use csv::Writer;
use serde::Serialize;
use std::fs::File;
use std::io::BufWriter;

pub struct Logger {
    trades_writer: Writer<BufWriter<File>>,
    snapshot_writer: Writer<BufWriter<File>>,
}

#[derive(Serialize)]
struct TradeRecord {
    buy_order_id: u64,
    sell_order_id: u64,
    price: f64,
    quantity: u32,
    timestamp: u64,
}

#[derive(Serialize)]
struct SnapshotRecord {
    /// Simulation time (deterministic tick count)
    tick_ms: u128,
    total_orders: usize,
    trades_executed: usize,
    state_signature: String,
}

impl Logger {
    pub fn new(trades_path: &str, snapshot_path: &str) -> Result<Self> {
        let trades_file = File::create(trades_path)?;
        let snapshot_file = File::create(snapshot_path)?;

        let trades_writer = Writer::from_writer(BufWriter::new(trades_file));
        let snapshot_writer = Writer::from_writer(BufWriter::new(snapshot_file));

        Ok(Logger {
            trades_writer,
            snapshot_writer,
        })
    }

    pub fn log_trade(&mut self, t: &Trade) -> Result<()> {
        let rec = TradeRecord {
            buy_order_id: t.buy_order_id,
            sell_order_id: t.sell_order_id,
            price: t.price,
            quantity: t.quantity,
            timestamp: t.timestamp,
        };
        self.trades_writer.serialize(rec)?;
        self.trades_writer.flush()?;
        Ok(())
    }

    pub fn snapshot(&mut self, state: &ExchangeState, tick_ms: u128) -> Result<()> {
        let rec = SnapshotRecord {
            tick_ms,
            total_orders: state
                .order_book
                .bids
                .values()
                .map(|q| q.len())
                .sum::<usize>()
                + state
                    .order_book
                    .asks
                    .values()
                    .map(|q| q.len())
                    .sum::<usize>(),
            trades_executed: state.trades.len(),
            state_signature: state.state_signature(),
        };
        self.snapshot_writer.serialize(rec)?;
        self.snapshot_writer.flush()?;
        Ok(())
    }
}
