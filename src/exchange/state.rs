use crate::exchange::order::Trade;
use crate::exchange::order_book::OrderBook;
use std::collections::HashMap;

#[derive(Debug)]
pub struct Account {
    pub id: u64,
    pub cash_balance: i64,
    pub stock_balance: u32,
}

impl Account {
    pub fn new(id: u64, cash: f64, stock: u32) -> Self {
        Account {
            id,
            cash_balance: (cash * 100.0).round() as i64,
            stock_balance: stock,
        }
    }
}

#[derive(Debug)]
pub struct ExchangeState {
    pub accounts: HashMap<u64, Account>,
    pub order_book: OrderBook,
    pub trades: Vec<Trade>,
    pub time: u64,
}

impl ExchangeState {
    pub fn new() -> Self {
        ExchangeState {
            accounts: HashMap::new(),
            order_book: OrderBook::new(),
            trades: Vec::new(),
            time: 0,
        }
    }

    pub fn create_account(&mut self, id: u64, cash: f64, stock: u32) {
        self.accounts.insert(id, Account::new(id, cash, stock));
    }

    pub fn apply_trade(&mut self, trade: &Trade) {
        // For Phase1 we assume buy.trader_id == buy_order_id etc. Simplify mapping.
        let buy_tid = trade.buy_order_id;
        let sell_tid = trade.sell_order_id;
        let qty = trade.quantity as f64;
        let price = trade.price;

        let trade_price_cents = (trade.price * 100.0).round() as i64;
        let trade_value_cents = trade_price_cents * trade.quantity as i64;

        let (low_id, high_id) = if trade.buy_order_id < trade.sell_order_id {
            (trade.buy_order_id, trade.sell_order_id)
        } else {
            (trade.sell_order_id, trade.buy_order_id)
        };

        // Deduct cash from buyer, add stock
        if let Some(buyer) = self.accounts.get_mut(&buy_tid) {
            buyer.cash_balance -= trade_value_cents;
            buyer.stock_balance += trade.quantity;
        }

        // Add cash to seller, deduct stock
        if let Some(seller) = self.accounts.get_mut(&sell_tid) {
            seller.cash_balance += trade_value_cents;
            if seller.stock_balance >= trade.quantity {
                seller.stock_balance -= trade.quantity;
            } else {
                // allow negative for Phase1? We'll just floor at 0 and record discrepancy
                seller.stock_balance = 0;
            }
        }

        self.trades.push(trade.clone());
    }

    // Simple state hash: count of trades + total cash sum (not cryptographic)
    pub fn state_signature(&self) -> String {
        let total_cash: i64 = self.accounts.values().map(|a| a.cash_balance).sum();
        let total_trades = self.trades.len();

        // format!("trades:{} cash_sum:{:.2}", self.trades.len(), total_cash);
        format!(
            "trades:{} cash_cents:{:.2}",
            total_trades,
            (total_cash as f64 / 100.0)
        )
    }

    pub fn print_accounts(&self) {
        println!("\n--- Account States ---");
        let mut ids: Vec<_> = self.accounts.keys().cloned().collect();
        ids.sort();
        for id in ids {
            let acc = &self.accounts[&id];
            println!(
                "Trader {:<3} | Cash: {:>10.2} | Stock: {:>5}",
                id,
                acc.cash_balance as f64 / 100.0,
                acc.stock_balance
            );
        }
    }

    /// Advance the simulated clock by one tick (or given ticks)
    pub fn advance_time(&mut self, delta: u64) {
        self.time += delta;
    }

    /// Get current simulated time
    pub fn current_time(&self) -> u64 {
        self.time
    }
}
