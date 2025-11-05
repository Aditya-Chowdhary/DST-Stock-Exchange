use crate::exchange::state::ExchangeState;
use csv::Writer;
use std::fs::File;
use std::io::BufWriter;

pub struct MetricsCollector {
    writer: Writer<BufWriter<File>>,
}

impl MetricsCollector {
    pub fn new(path: &str) -> anyhow::Result<Self> {
        let file = File::create(path)?;
        let mut writer = Writer::from_writer(BufWriter::new(file));
        // writer.write_record(&["tick", "mid_price", "spread", "open_orders", "trades", "faults"])?;
        writer.write_record(&["tick", "mid_price", "spread", "trades", "faults"])?;
        Ok(Self { writer })
    }

    pub fn record(
        &mut self,
        tick: u64,
        state: &ExchangeState,
        fault_count: usize,
    ) -> anyhow::Result<()> {
        let mid_price = match (
            state.order_book.best_bid_price(),
            state.order_book.best_ask_price(),
        ) {
            (Some(bid), Some(ask)) => (bid + ask) / 2.0,
            _ => 0.0,
        };
        let spread = match (
            state.order_book.best_bid_price(),
            state.order_book.best_ask_price(),
        ) {
            (Some(bid), Some(ask)) => ask - bid,
            _ => 0.0,
        };

        self.writer.serialize((
            tick,
            format!("{:.2}", mid_price),
            format!("{:.2}", spread),
            // state.order_book.total_open_orders(),
            state.trades.len(),
            fault_count,
        ))?;
        Ok(())
    }

    pub fn flush(&mut self) -> anyhow::Result<()> {
        self.writer.flush()?;
        Ok(())
    }
}
