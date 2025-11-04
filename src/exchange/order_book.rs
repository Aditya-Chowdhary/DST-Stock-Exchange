use crate::exchange::order::{Order, Side};
use ordered_float::OrderedFloat;
use std::collections::{BTreeMap, VecDeque};

/// Represents the in-memory order book.
/// - Bids: Buy orders, sorted descending by price
/// - Asks: Sell orders, sorted ascending by price
///
/// Uses `OrderedFloat<f64>` for map keys since `f64` doesn’t implement `Ord`.
#[derive(Debug)]
pub struct OrderBook {
    pub bids: BTreeMap<OrderedFloat<f64>, VecDeque<Order>>,
    pub asks: BTreeMap<OrderedFloat<f64>, VecDeque<Order>>,
}

impl OrderBook {
    /// Create an empty order book
    pub fn new() -> Self {
        OrderBook {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
        }
    }

    /// Insert an order into the book
    pub fn insert(&mut self, order: Order) {
        match order.side {
            Side::Buy => {
                let q = self
                    .bids
                    .entry(OrderedFloat(order.price))
                    .or_insert_with(VecDeque::new);
                q.push_back(order);
            }
            Side::Sell => {
                let q = self
                    .asks
                    .entry(OrderedFloat(order.price))
                    .or_insert_with(VecDeque::new);
                q.push_back(order);
            }
        }
    }

    /// Cancel an order by ID
    pub fn cancel(&mut self, order_id: u64) -> Option<Order> {
        for (_price, q) in self.bids.iter_mut().chain(self.asks.iter_mut()) {
            if let Some(pos) = q.iter().position(|o| o.id == order_id) {
                return q.remove(pos);
            }
        }
        None
    }

    /// Get the best (highest) bid price
    pub fn best_bid_price(&self) -> Option<f64> {
        self.bids.keys().rev().next().map(|p| p.0)
    }

    /// Get the best (lowest) ask price
    pub fn best_ask_price(&self) -> Option<f64> {
        self.asks.keys().next().map(|p| p.0)
    }

    /// Remove and return the best bid order
    pub fn pop_best_bid(&mut self) -> Option<Order> {
        if let Some((&price, queue)) = self.bids.iter_mut().rev().next() {
            let order = queue.pop_front();
            if queue.is_empty() {
                self.bids.remove(&price);
            }
            return order;
        }
        None
    }

    /// Remove and return the best ask order
    pub fn pop_best_ask(&mut self) -> Option<Order> {
        if let Some((&price, queue)) = self.asks.iter_mut().next() {
            let order = queue.pop_front();
            if queue.is_empty() {
                self.asks.remove(&price);
            }
            return order;
        }
        None
    }

    /// Print the top few levels of the order book for debugging
    pub fn pretty_print(&self) {
        println!("--- ORDER BOOK ---");
        println!("Asks (lowest 10):");
        for (price, q) in self.asks.iter().take(10) {
            let qty: u32 = q.iter().map(|o| o.quantity).sum();
            println!("  {:.2} -> {} orders (qty {})", price.0, q.len(), qty);
        }

        println!("Bids (highest 10):");
        for (price, q) in self.bids.iter().rev().take(10) {
            let qty: u32 = q.iter().map(|o| o.quantity).sum();
            println!("  {:.2} -> {} orders (qty {})", price.0, q.len(), qty);
        }
        println!("------------------");
    }

    /// Verify that internal ordering is consistent
    pub fn is_sorted(&self) -> bool {
        // Always true since BTreeMap maintains key order
        true
    }
}
