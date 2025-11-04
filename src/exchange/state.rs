use crate::exchange::order_book::OrderBook;
use crate::exchange::order::Trade;
use std::collections::HashMap;

#[derive(Debug)]
pub struct Account {
    pub id: u64,
    pub cash_balance: f64,
    pub stock_balance: u32,
}

impl Account {
    pub fn new(id: u64, cash: f64, stock: u32) -> Self {
        Account {
            id,
            cash_balance: cash,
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

        // Deduct cash from buyer, add stock
        if let Some(buyer) = self.accounts.get_mut(&buy_tid) {
            buyer.cash_balance -= price * qty;
            buyer.stock_balance += trade.quantity;
        }

        // Add cash to seller, deduct stock
        if let Some(seller) = self.accounts.get_mut(&sell_tid) {
            seller.cash_balance += price * qty;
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
        let mut total_cash = 0.0f64;
        for acc in self.accounts.values() {
            total_cash += acc.cash_balance;
        }
        format!("trades:{} cash_sum:{:.2}", self.trades.len(), total_cash)
    }

    pub fn print_accounts(&self)  {
        println!("\n--- Account States ---");
        let mut ids: Vec<_> = self.accounts.keys().cloned().collect();
        ids.sort();
        for id in ids {
            let acc = &self.accounts[&id];
            println!(
                "Trader {:<3} | Cash: {:>10.2} | Stock: {:>5}",
                id, acc.cash_balance, acc.stock_balance
            );
        }
    }
}
