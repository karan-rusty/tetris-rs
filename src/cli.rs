use std::env;

pub struct Cli {
    pub seed: u64,
    pub selftest: bool,
    pub replay: Option<String>,
}

pub const USAGE: &str = "usage: trp [--seed N] [--selftest] [--replay FILE]";

fn fail(msg: &str) -> ! {
    println!("trp: {msg}\n{USAGE}");
    std::process::exit(2);
}

fn number(s: &str) -> u64 {
    s.parse()
        .unwrap_or_else(|_| fail(&format!("bad seed number: {s}")))
}

pub fn parse() -> Cli {
    let mut cli = Cli {
        seed: 42,
        selftest: false,
        replay: None,
    };
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--selftest" => cli.selftest = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                std::process::exit(0);
            }
            "--seed" => {
                cli.seed = number(&args.next().unwrap_or_else(|| fail("--seed needs N")));
            }
            "--replay" => {
                cli.replay = Some(args.next().unwrap_or_else(|| fail("--replay needs FILE")));
            }
            _ if arg.starts_with("--seed=") => cli.seed = number(&arg[7..]),
            _ if arg.starts_with("--replay=") => cli.replay = Some(arg[9..].to_string()),
            other => fail(&format!("unknow argument {other}")),
        }
    }
    cli
}
