use crate::Answer;
use std::hint::black_box;
use std::time::{Duration, Instant};

pub struct Timing {
    pub duration: Duration,
    pub iterations: u128,
}

pub struct DayResult {
    pub parse: Timing,
    pub part_a: (Answer, Timing),
    pub part_b: (Answer, Timing),
}

pub(crate) fn part_run<I: Copy, T>(f: impl Fn(I) -> T, input: I, benchmark: bool) -> (T, Timing) {
    let start = Instant::now();
    let result = {
        #[cfg(all(feature = "dhat-heap", not(test)))]
        let _profiler = dhat::Profiler::new_heap();
        f(input)
    };
    let duration = start.elapsed();
    let (duration, iterations) = if !benchmark {
        (duration, 1)
    } else {
        let n = (Duration::from_secs(1).as_nanos() / duration.as_nanos().max(10)).clamp(3, 10000);
        let mut timers = Vec::with_capacity(n as usize);
        for _ in 0..n {
            let start = Instant::now();
            black_box(f(black_box(input)));
            timers.push(start.elapsed());
        }
        timers.sort_unstable();
        (timers[timers.len() / 2], n)
    };
    (
        result,
        Timing {
            duration,
            iterations,
        },
    )
}

pub type Solutions = fn(&str, bool) -> DayResult;

macro_rules! register_day {
    ($day:ident) => {
        |input, benchmark| {
            let (data, timing) = $crate::runner::part_run($day::parse, input, benchmark);
            $crate::runner::DayResult {
                parse: timing,
                part_a: $crate::runner::part_run($day::part_a, &data, benchmark),
                part_b: $crate::runner::part_run($day::part_b, &data, benchmark),
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static PARSES: AtomicUsize = AtomicUsize::new(0);

    fn parse(input: &str) -> &str {
        PARSES.fetch_add(1, Ordering::Relaxed);
        input.trim()
    }

    fn part_a(input: &str) -> Answer {
        Answer::Number(input.len() as i64)
    }

    fn part_b(input: &str) -> Answer {
        Answer::String(input.to_owned().into())
    }

    #[test]
    fn shares_parsed_input() {
        let run: crate::Solutions = register_day!(self);
        let result = run(" abc ", false);
        assert_eq!(PARSES.load(Ordering::Relaxed), 1);
        assert_eq!(result.parse.iterations, 1);
        assert_eq!(result.part_a.0, Answer::Number(3));
        assert_eq!(result.part_b.0, Answer::String("abc".into()));
    }
}
