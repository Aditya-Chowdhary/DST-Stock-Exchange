use rand_chacha::ChaCha8Rng;
use rand::{Rng, SeedableRng};
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FaultType {
    None,
    Delay(u64),
    Drop(f64),
    Duplicate(f64),
    Freeze(u64),
}

pub struct FaultInjector {
    rng: ChaCha8Rng,
    freeze_ticks_left: u64,
}

impl FaultInjector {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
            freeze_ticks_left: 0,
        }
    }

    pub fn inject(&mut self, tick: u64) -> FaultType {
        // Already frozen
        if self.freeze_ticks_left > 0 {
            self.freeze_ticks_left -= 1;
            return FaultType::Freeze(self.freeze_ticks_left);
        }

        let roll: f64 = self.rng.r#gen();
        match roll {
            x if x < 0.01 => FaultType::Drop(roll),          // drop 1% of events
            x if x < 0.02 => FaultType::Duplicate(roll),      // duplicate 1%
            x if x < 0.025 => {                               // 0.5% chance of freeze
                self.freeze_ticks_left = 3;
                FaultType::Freeze(3)
            }
            _ => FaultType::None,
        }
    }

    pub fn active(&self) -> bool {
        self.freeze_ticks_left > 0
    }
}
