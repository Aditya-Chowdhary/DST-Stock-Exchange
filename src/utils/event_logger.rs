use crate::exchange::order::Side;
use crate::simulation::event::Event;
use csv::Writer;
use std::fs::File;
use std::io::BufWriter;

pub struct EventLogger {
    writer: Writer<BufWriter<File>>,
}

impl EventLogger {
    pub fn new(path: &str) -> anyhow::Result<Self> {
        let file = File::create(path)?;
        let writer = Writer::from_writer(BufWriter::new(file));

        Ok(EventLogger { writer })
    }

    pub fn log_event(&mut self, tick: u64, event: &Event) -> anyhow::Result<()> {
        match event {
            Event::PlaceOrder(order) => {
                self.writer.serialize((
                    tick,
                    "PlaceOrder",
                    order.trader_id,
                    format!("{:?}", order.side),
                    order.price,
                    order.quantity,
                ))?;
            }
            Event::CancelOrder(order_id) => {
                self.writer
                    .serialize((tick, "CancelOrder", order_id, "", 0.0, 0))?;
            }
            Event::AdvanceTime(delta) => {
                self.writer
                    .serialize((tick, "AdvanceTime", "", "", 0.0, *delta))?;
            }
            Event::Fault(fault) => {
                self.writer
                    .serialize((tick, format!("Fault({:?})", fault), "", "", 0.0, 0))?;
            }
        }

        Ok(())
    }

    pub fn flush(&mut self) -> anyhow::Result<()> {
        self.writer.flush()?;
        Ok(())
    }
}
