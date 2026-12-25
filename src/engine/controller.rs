use super::config::BenchmarkConfig;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    All,
    Cpu,
    Multicore,
    Memory,
    Hardware,
}
impl Mode {
    pub fn parse() -> Result<(Self, BenchmarkConfig), String> {
        let mut args = std::env::args().skip(1);
        let arg = args.next().unwrap_or_else(|| "all".into());
        let mode = match arg.to_ascii_lowercase().as_str() {
            "all" => Self::All,
            "cpu" => Self::Cpu,
            "multicore" => Self::Multicore,
            "memory" => Self::Memory,
            "hardware" => Self::Hardware,
            _ => return Err("Invalid benchmark mode".into()),
        };
        let mut config = BenchmarkConfig::default();
        if let Some(flag) = args.next() {
            if flag != "--passes" {
                return Err("Expected --passes".into());
            }
            config.repetitions = args
                .next()
                .ok_or("Missing pass count")?
                .parse()
                .map_err(|_| "Invalid pass count")?;
        }
        if args.next().is_some() {
            return Err("Too many arguments".into());
        }
        config.validate()?;
        Ok((mode, config))
    }
    pub fn includes(self, mode: Self) -> bool {
        self == Self::All || self == mode
    }
}
impl Mode {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Full Benchmark",
            Self::Cpu => "CPU Single Core",
            Self::Multicore => "CPU Multicore",
            Self::Memory => "Memory & Cache",
            Self::Hardware => "Hardware Information",
        }
    }
}
