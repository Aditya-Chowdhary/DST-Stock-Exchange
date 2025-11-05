use clap::Parser;

/// Deterministic Stock Exchange Simulator Configuration
#[derive(Parser, Debug, Clone)]
#[command(
    author,
    version,
    about = "Stock Exchange DST Simulator with Mode Presets"
)]
pub struct Config {
    // ─────────────────────────────────────────────────────────────
    //  Simulation parameters
    // ─────────────────────────────────────────────────────────────
    /// Number of events to simulate
    #[arg(short = 'e', long, default_value_t = 500)]
    pub num_events: usize,

    /// Number of traders (agents)
    #[arg(short = 't', long, default_value_t = 5)]
    pub num_traders: u64,

    /// Initial cash per trader (in dollars)
    #[arg(long, default_value_t = 100_000.0)]
    pub initial_cash: f64,

    /// Initial stock holdings per trader
    #[arg(long, default_value_t = 100)]
    pub initial_stock: u32,

    // /// Price tick size (granularity, e.g. 0.05 for 5 cents)
    // #[arg(long, default_value_t = 0.05)]
    // pub tick_size: f64,

    // ─────────────────────────────────────────────────────────────
    //  Determinism and chaos control
    // ─────────────────────────────────────────────────────────────
    /// RNG seed for deterministic simulation
    #[arg(short = 's', long, default_value_t = 42)]
    pub seed: u64,

    /// Fault mode: normal | drop-demo | duplicate-demo | freeze-demo | chaos-demo
    #[arg(short = 'm', long, default_value = "normal")]
    pub mode: String,

    /// Probability of message drop (0.0 - 1.0)
    #[arg(long)]
    pub p_drop: Option<f64>,

    /// Probability of duplicate (0.0 - 1.0)
    #[arg(long)]
    pub p_duplicate: Option<f64>,

    /// Probability of freeze (0.0 - 1.0)
    #[arg(long)]
    pub p_freeze: Option<f64>,

    /// Freeze duration in ticks
    #[arg(long)]
    pub freeze_duration: Option<u64>,

    // ─────────────────────────────────────────────────────────────
    //  Logging and output
    // ─────────────────────────────────────────────────────────────
    /// Output log directory
    #[arg(short = 'l', long, default_value = "logs")]
    pub log_dir: String,

    /// Whether to render charts after run
    #[arg(long, default_value_t = true)]
    pub plot: bool,
}

impl Config {
    /// Normalize probabilities based on selected mode (if not manually overridden)
    pub fn resolve_mode_defaults(&mut self) {
        // Default fault profiles per mode
        match self.mode.as_str() {
            "normal" => {
                self.p_drop.get_or_insert(0.0);
                self.p_duplicate.get_or_insert(0.0);
                self.p_freeze.get_or_insert(0.0);
                self.freeze_duration.get_or_insert(0);
            }
            "drop-demo" => {
                self.p_drop.get_or_insert(0.02);
                self.p_duplicate.get_or_insert(0.0);
                self.p_freeze.get_or_insert(0.0);
                self.freeze_duration.get_or_insert(0);
            }
            "duplicate-demo" => {
                self.p_drop.get_or_insert(0.0);
                self.p_duplicate.get_or_insert(0.02);
                self.p_freeze.get_or_insert(0.0);
                self.freeze_duration.get_or_insert(0);
            }
            "freeze-demo" => {
                self.p_drop.get_or_insert(0.0);
                self.p_duplicate.get_or_insert(0.0);
                self.p_freeze.get_or_insert(0.01);
                self.freeze_duration.get_or_insert(3);
            }
            "chaos-demo" => {
                self.p_drop.get_or_insert(0.01);
                self.p_duplicate.get_or_insert(0.01);
                self.p_freeze.get_or_insert(0.005);
                self.freeze_duration.get_or_insert(4);
            }
            _ => {
                eprintln!("Unknown mode '{}', defaulting to normal.", self.mode);
                self.mode = "normal".to_string();
                self.p_drop.get_or_insert(0.0);
                self.p_duplicate.get_or_insert(0.0);
                self.p_freeze.get_or_insert(0.0);
                self.freeze_duration.get_or_insert(0);
            }
        }
    }

    /// Pretty-print the resolved configuration
    pub fn summary(&self) {
        println!(
            "\n Simulation Configuration:
 ├─ Events:           {}
 ├─ Traders:          {}
 ├─ Initial Cash:     ${:.2}
 ├─ Initial Stock:    {}
 ├─ Seed:             {}
 ├─ Mode:             {}
 ├─ Faults: drop={:.3}, dup={:.3}, freeze={:.3} ({} ticks)
 └─ Logs:             {}\n",
            self.num_events,
            self.num_traders,
            self.initial_cash,
            self.initial_stock,
            self.seed,
            self.mode,
            self.p_drop.unwrap_or(0.0),
            self.p_duplicate.unwrap_or(0.0),
            self.p_freeze.unwrap_or(0.0),
            self.freeze_duration.unwrap_or(0),
            self.log_dir,
        );
    }
}
