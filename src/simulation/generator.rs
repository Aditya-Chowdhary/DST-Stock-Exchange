use super::event::Event;
use crate::exchange::order::{Order, OrderType, Side};
use crate::utils::event_logger::EventLogger;
use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

pub struct TraderGenerator {
    rng: ChaCha8Rng,
    num_traders: u64,
    tick: u64,
}

impl TraderGenerator {
    pub fn new(seed: u64, num_traders: u64) -> Self {
        TraderGenerator {
            rng: ChaCha8Rng::seed_from_u64(seed),
            num_traders,
            tick: 0,
        }
    }

    /// Generate a single deterministic event (buy/sell order)
    pub fn next_event(&mut self) -> Event {
        self.tick += 1;

        let trader_id = self.rng.gen_range(1..=self.num_traders);
        let side = if self.rng.gen_bool(0.5) {
            Side::Buy
        } else {
            Side::Sell
        };

        let raw_price = 100.0 + self.rng.gen_range(-5.0..5.0);
        let price = (raw_price * 100.0f64).round() / 100.0;

        let qty = self.rng.gen_range(1..20);

        let order = Order {
            id: self.tick,
            trader_id,
            side,
            order_type: OrderType::Limit,
            price,
            quantity: qty,
            timestamp: self.tick,
        };

        Event::PlaceOrder(order)
    }

    /// Deterministically generate a full batch of events
    pub fn generate_and_log_events(
        &mut self,
        count: usize,
        log_path: &str,
    ) -> anyhow::Result<Vec<Event>> {
        let mut logger = EventLogger::new(log_path)?;
        let mut events = Vec::with_capacity(count);

        for _ in 0..count {
            let event = self.next_event();
            logger.log_event(self.tick, &event, None)?;
            events.push(event);
        }

        logger.flush()?;
        Ok(events)
    }
}
