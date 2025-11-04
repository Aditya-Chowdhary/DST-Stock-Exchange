use super::event::Event;
use crate::exchange::matching_engine::MatchingEngine;

/// Simple deterministic event scheduler
pub struct Scheduler<'a> {
    pub engine: MatchingEngine<'a>,
}

impl<'a> Scheduler<'a> {
    pub fn new(engine: MatchingEngine<'a>) -> Self {
        Scheduler { engine }
    }

    pub fn run(&mut self, events: Vec<Event>) {
        for event in events {
            match event {
                Event::PlaceOrder(order) => {
                    self.engine.process_order(order);
                    self.engine.flush_matches();
                }
                Event::CancelOrder(order_id) => {
                    let _ = self.engine.state.order_book.cancel(order_id);
                }
                Event::Fault(_) => {
                    // In Phase 3, we'll handle injected faults
                }
                Event::AdvanceTime(ticks) => {
                    self.engine.state.time += ticks;
                }
            }

            // Advance time deterministically each event tick
            self.engine.state.advance_time(1);
            let sim_time = self.engine.state.current_time() as u128;

            // Snapshot with deterministic time
            let _ = self.engine.logger.snapshot(&self.engine.state, sim_time);
        }
    }
}
