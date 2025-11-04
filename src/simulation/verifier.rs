use crate::exchange::state::ExchangeState;

#[derive(Default)]
pub struct Verifier {
    pub invariant_failures: u64,
}

impl Verifier {
    pub fn new() -> Self {
        Self {
            invariant_failures: 0,
        }
    }

    pub fn check_invariants(&mut self, state: &ExchangeState) {
        // 1. Total cash invariant
        let total_cash: i64 = state.accounts.values().map(|a| a.cash_balance).sum();
        let expected_cash: i64 = state.initial_total_cash; // add this to ExchangeState in phase 1

        if total_cash != expected_cash {
            eprintln!(
                "!! Invariant failed: Total cash drifted. Expected {}, got {}",
                expected_cash, total_cash
            );
            self.invariant_failures += 1;
        }

        // 2. No negative balances
        for acc in state.accounts.values() {
            if acc.cash_balance < 0 {
                eprintln!(
                    "FAIL: Invariant failed: Trader {} has negative cash {}",
                    acc.id, acc.cash_balance
                );
                self.invariant_failures += 1;
            }
        }

        // 3. No self-trades (optional if already enforced)
        for trade in &state.trades {
            if trade.buy_order_id == trade.sell_order_id {
                eprintln!(
                    "FAIL: Invariant failed: Self-trade detected in trade {:?}",
                    trade
                );
                self.invariant_failures += 1;
            }
        }
    }
}
