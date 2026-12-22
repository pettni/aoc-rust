use aoc::{YEARS, get_default_data_path, get_solutions};
use clap::{ArgAction, Parser, Subcommand};
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

#[derive(Parser)]
#[command(name = "advent_of_code", version, about)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Run(RunArgs),
    RunAll(RunAllArgs),
}

#[derive(Parser)]
struct RunArgs {
    #[arg(short, long, default_value_t = YEARS.last().unwrap().0)]
    pub year: u32,
    #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..))]
    pub day: u32,
    #[arg(short, long, default_value=None)]
    pub input: Option<PathBuf>,
    #[arg(long, short, action=ArgAction::SetTrue)]
    pub benchmark: bool,
}

#[derive(Parser)]
struct RunAllArgs {
    #[arg(long, short, action=ArgAction::SetTrue)]
    pub benchmark: bool,
    #[arg(short, long, default_value=None)]
    pub year: Option<u32>,
}

fn main_run(args: &RunArgs) -> Result<Duration, Box<dyn std::error::Error>> {
    let run = get_solutions(args.year, args.day);

    let path: PathBuf = args
        .input
        .clone()
        .unwrap_or_else(|| get_default_data_path(args.year, args.day));
    let data =
        fs::read_to_string(&path).unwrap_or_else(|_| panic!("Couldn't open file {:?}", path));

    let result = run(&data, args.benchmark);
    let (a, time_a) = result.part_a;
    let (b, time_b) = result.part_b;
    let total = result.parse.duration + time_a.duration + time_b.duration;
    let ms_parse = result.parse.duration.as_secs_f64() * 1e3;
    println!(
        "{:<24} {ms_parse:>10.3}ms [N={}]",
        "Parse:", result.parse.iterations
    );
    let ms_a = time_a.duration.as_secs_f64() * 1e3;
    let ms_b = time_b.duration.as_secs_f64() * 1e3;
    println!("Part a: {a:<16} {ms_a:>10.3}ms [N={}]", time_a.iterations);
    println!("Part b: {b:<16} {ms_b:>10.3}ms [N={}]", time_b.iterations);
    Ok(total)
}

fn main_run_all(args: &RunAllArgs) -> Result<(), Box<dyn std::error::Error>> {
    let mut total_duration: Duration = Duration::default();
    for &(year, solutions) in YEARS {
        if args.year.is_some_and(|y| y != year) {
            continue;
        }
        println!("====================================================");
        println!("Running year {year}");
        println!("====================================================");
        for day in 1..=solutions.len() {
            let args = RunArgs {
                year,
                day: day as u32,
                input: None,
                benchmark: args.benchmark,
            };
            println!("Running day {day:02}");
            let day_duration = main_run(&args)?;
            total_duration += day_duration;
        }
    }
    println!("{:=>40}", "");
    println!("Total duration: {total_duration:.3?}");

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    match &args.command {
        Commands::Run(cmd_args) => main_run(cmd_args).map(|_| ())?,
        Commands::RunAll(cmd_args) => main_run_all(cmd_args)?,
    }

    Ok(())
}
