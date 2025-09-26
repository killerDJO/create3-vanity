use std::env;

mod constants;
mod cpu_solver;

use crate::cpu_solver::cpu_solve;

#[derive(Debug, PartialEq, Eq)]
enum Solver {
    Cpu,
    Gpu,
}

impl Solver {
    fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "cpu" => Some(Solver::Cpu),
            "gpu" => Some(Solver::Gpu),
            _ => None,
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 4 {
        eprintln!("Usage: {} <factory> <prefix> <solver: cpu|gpu>", args[0]);
        std::process::exit(1);
    }

    let factory = &args[1];
    let prefix = &args[2];
    let solver = match Solver::from_str(&args[3]) {
        Some(s) => s,
        None => {
            eprintln!("Invalid solver. Use 'cpu' or 'gpu'.");
            std::process::exit(1);
        }
    };

    if solver == Solver::Cpu {
        cpu_solve(factory, prefix);
    } else {
        eprintln!("GPU solver not implemented yet.");
        std::process::exit(1);
    }
}
