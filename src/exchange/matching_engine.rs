use crate::exchange::order::{Order, Trade};
use crate::exchange::state::ExchangeState;
use crate::utils::logger::Logger;

pub struct MatchingEngine<'a> {
    pub state: &'a mut ExchangeState,
    pub logger: &'a mut Logger,
    next_trade_ts: u64,
}

impl<'a> MatchingEngine<'a> {
    pub fn new(state: &'a mut ExchangeState, logger: &'a mut Logger) -> Self {
        MatchingEngine {
            state,
            logger,
            next_trade_ts: 1,
        }
    }

    pub fn process_order(&mut self, order: Order) {
        // Insert into order book
        self.state.order_book.insert(order);
    }

    // Call to process possible matches until no cross exists
    pub fn flush_matches(&mut self) {
        loop {
            let best_bid = self.state.order_book.best_bid_price();
            let best_ask = self.state.order_book.best_ask_price();

            match (best_bid, best_ask) {
                (Some(bid_p), Some(ask_p)) if bid_p >= ask_p => {
                    // We have cross: pop both sides' earliest orders
                    let buy_opt = self.state.order_book.pop_best_bid();
                    let sell_opt = self.state.order_book.pop_best_ask();

                    if buy_opt.is_none() || sell_opt.is_none() {
                        break;
                    }

                    let mut buy = buy_opt.unwrap();
                    let mut sell = sell_opt.unwrap();

                    if buy.trader_id == sell.trader_id {
                        // Reinsert to preserve book integrity
                        self.state.order_book.insert(buy);
                        self.state.order_book.insert(sell);
                        break;
                    }

                    // Decide trade qty
                    let trade_qty = std::cmp::min(buy.quantity, sell.quantity);
                    // Price: use aggressor price (here, buy's price if buy placed last; simple rule: use sell.price)
                    let trade_price = sell.price;

                    // Create Trade
                    let trade = Trade {
                        buy_order_id: buy.id,
                        sell_order_id: sell.id,
                        buy_trader_id: buy.trader_id,
                        sell_trader_id: sell.trader_id,
                        price: trade_price,
                        quantity: trade_qty,
                        timestamp: self.state.current_time(),
                    };
                    self.next_trade_ts += 1;

                    // Apply trade
                    self.state.apply_trade(&trade);

                    // Log trade
                    let _ = self.logger.log_trade(&trade);

                    // If buy partially filled, push remainder back to book
                    if buy.quantity > trade_qty {
                        buy.quantity -= trade_qty;
                        self.state.order_book.insert(buy);
                    }

                    if sell.quantity > trade_qty {
                        sell.quantity -= trade_qty;
                        self.state.order_book.insert(sell);
                    }
                }
                _ => break,
            }
        }
    }
}
