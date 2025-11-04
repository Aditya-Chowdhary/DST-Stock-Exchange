use std::fs::File;
use std::io::BufWriter;
use csv::Writer;
use crate::simulation::event::Event;
use crate::simulation::fault_injector::FaultType;

pub struct EventLogger {
    writer: Writer<BufWriter<File>>,
}

impl EventLogger {
    pub fn new(path: &str) -> anyhow::Result<Self> {
        let file = File::create(path)?;
        let mut writer = Writer::from_writer(BufWriter::new(file));

        writer.write_record(&["tick", "event_type", "trader_id", "side", "price", "quantity", "fault"])?;
        Ok(EventLogger { writer })
    }

    /// Log an event (PlaceOrder, CancelOrder, etc.)
    pub fn log_event(&mut self, tick: u64, event: &Event, fault: Option<&FaultType>) -> anyhow::Result<()> {
        let fault_desc = fault.map(|f| format!("{:?}", f)).unwrap_or_else(|| "None".to_string());

        match event {
            Event::PlaceOrder(order) => {
                self.writer.serialize((
                    tick,
                    "PlaceOrder",
                    order.trader_id.to_string(),
                    format!("{:?}", order.side),
                    format!("{:.2}", order.price),
                    order.quantity.to_string(),
                    fault_desc,
                ))?;
            }
            Event::CancelOrder(order_id) => {
                self.writer.serialize((
                    tick, "CancelOrder", order_id.to_string(), "", "", "", fault_desc,
                ))?;
            }
            Event::AdvanceTime(delta) => {
                self.writer.serialize((
                    tick, "AdvanceTime", "", "", "", delta.to_string(), fault_desc,
                ))?;
            }
            Event::Fault(fault_type) => {
                self.writer.serialize((
                    tick, "Fault", "", "", "", "", format!("{:?}", fault_type),
                ))?;
            }
        }
        Ok(())
    }

    pub fn flush(&mut self) -> anyhow::Result<()> {
        self.writer.flush()?;
        Ok(())
    }
}
