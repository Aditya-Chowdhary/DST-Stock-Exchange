use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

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
    p_drop: f64,
    p_dup: f64,
    p_freeze: f64,
    freeze_duration: u64,
    freeze_ticks_left: u64,
}

impl FaultInjector {
    pub fn new_with_config(
        seed: u64,
        p_drop: f64,
        p_dup: f64,
        p_freeze: f64,
        freeze_duration: u64,
    ) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
            p_drop,
            p_dup,
            p_freeze,
            freeze_duration,
            freeze_ticks_left: 0,
        }
    }

    pub fn inject(&mut self, tick: u64) -> FaultType {
        if self.freeze_ticks_left > 0 {
            self.freeze_ticks_left -= 1;
            return FaultType::Freeze(self.freeze_ticks_left);
        }

        let roll: f64 = self.rng.r#gen();
        if roll < self.p_drop {
            FaultType::Drop(roll)
        } else if roll < self.p_drop + self.p_dup {
            FaultType::Duplicate(roll)
        } else if roll < self.p_drop + self.p_dup + self.p_freeze {
            self.freeze_ticks_left = self.freeze_duration;
            FaultType::Freeze(self.freeze_duration)
        } else {
            FaultType::None
        }
    }

    pub fn active(&self) -> bool {
        self.freeze_ticks_left > 0
    }
}
