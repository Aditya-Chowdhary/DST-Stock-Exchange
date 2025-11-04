use serde::{Serialize, Deserialize};
use std::fmt;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Side {
    Buy,
    Sell,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OrderType {
    Limit,
    Market,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Order {
    pub id: u64,
    pub trader_id: u64,
    pub side: Side,
    pub order_type: OrderType,
    pub price: f64,
    pub quantity: u32,
    pub timestamp: u64,
}

impl Order {
    pub fn limit(id: u64, side: Side, price: f64, quantity: u32, timestamp: u64) -> Self {
        Order {
            id,
            trader_id: id, // simple mapping: trader_id = id for Phase1
            side,
            order_type: OrderType::Limit,
            price,
            quantity,
            timestamp,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub buy_order_id: u64,
    pub sell_order_id: u64,
     pub buy_trader_id: u64,
    pub sell_trader_id: u64,
    pub price: f64,
    pub quantity: u32,
    pub timestamp: u64,
}

impl fmt::Display for Trade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Trade: buy={} sell={} price={} qty={} ts={}", 
               self.buy_order_id, self.sell_order_id, self.price, self.quantity, self.timestamp)
    }
}
