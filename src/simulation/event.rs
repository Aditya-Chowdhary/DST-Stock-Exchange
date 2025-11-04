use crate::exchange::order::{Order, OrderType, Side};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FaultType {
    Delay(u64),
    Drop(f64),
    Duplicate(f64),
    Freeze(u64),
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event {
    PlaceOrder(Order),
    CancelOrder(u64),
    Fault(FaultType),
    AdvanceTime(u64),
}

impl Event {
    pub fn tick(&self) -> u64 {
        match self {
            Event::PlaceOrder(o) => o.timestamp,
            Event::CancelOrder(_) => 0,
            Event::Fault(FaultType::Delay(t)) => *t,
            Event::AdvanceTime(t) => *t,
            _ => 0,
        }
    }
}
