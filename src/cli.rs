use clap::Parser;
#[derive(Parser)]
pub struct Cli {
    #[arg(long, default_value_t = 42)]
    pub seed: u64,
    #[arg(long)]
    pub selftest: bool,
    #[arg(long)]
    pub replay: Option<String>,
}
pub fn parse() -> Cli {
    Cli::parse()
}
