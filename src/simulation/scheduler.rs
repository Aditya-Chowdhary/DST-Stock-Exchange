use super::event::Event;
use crate::exchange::{matching_engine::MatchingEngine, state::ExchangeState};
use crate::simulation::{
    fault_injector::{FaultInjector, FaultType},
    verifier::Verifier,
};
use crate::utils::event_logger::EventLogger;
use crate::utils::logger::Logger;

pub struct Scheduler<'a> {
    pub engine: MatchingEngine<'a>,
    fault_injector: FaultInjector,
    verifier: Verifier,
    event_logger: EventLogger,
}

impl<'a> Scheduler<'a> {
    pub fn new(
        engine: MatchingEngine<'a>,
        seed: u64,
        event_log_path: &str,
    ) -> anyhow::Result<Self> {
        Ok(Scheduler {
            engine,
            fault_injector: FaultInjector::new(seed),
            verifier: Verifier::new(),
            event_logger: EventLogger::new(event_log_path)?,
        })
    }

    pub fn run(&mut self, events: Vec<Event>) {
        for (i, event) in events.iter().enumerate() {
            let tick = i as u64 + 1;

            // Inject deterministic fault
            let fault = self.fault_injector.inject(tick);
            let _ = self.event_logger.log_event(tick, event, Some(&fault));

            match fault {
                FaultType::Drop(_) => {
                    println!("Tick {}: DROPPED event", tick);
                    continue;
                }
                FaultType::Duplicate(_) => {
                    println!("Tick {}: DUPLICATED event", tick);
                    self.process_event(event);
                }
                FaultType::Freeze(remaining) => {
                    println!("Tick {}: FREEZE active for {} more ticks", tick, remaining);
                    continue;
                }
                FaultType::None => {}
                _ => {}
            }

            // Process event normally
            self.process_event(event);

            // Advance deterministic time
            self.engine.state.advance_time(1);

            // Verify invariants after each tick
            self.verifier.check_invariants(&self.engine.state);
        }
        self.event_logger.flush().unwrap();

        // Print final invariant summary
        if self.verifier.invariant_failures == 0 {
            println!("SUCCESS: All invariants passed!");
        } else {
            println!(
                "FAILURE: {} invariants failed.",
                self.verifier.invariant_failures
            );
        }
    }

    fn process_event(&mut self, event: &Event) {
        match event {
            Event::PlaceOrder(order) => {
                self.engine.process_order(order.clone());
                self.engine.flush_matches();
            }
            Event::CancelOrder(id) => {
                let _ = self.engine.state.order_book.cancel(*id);
            }
            Event::AdvanceTime(ticks) => {
                self.engine.state.advance_time(*ticks);
            }
            _ => {}
        }
    }
}
