use std::time::Duration;

use super::{Kind, RUNS, Timings};

#[test]
fn the_store_keeps_the_last_runs_and_warns_once() {
    let ms = Duration::from_millis;
    let mut timings = Timings::default();
    let hook = timings.stat(Kind::Hook, "cd", "a:1");
    assert_eq!(timings.stat(Kind::Hook, "cd", "a:1"), hook);
    let reply = timings.stat(Kind::Async, "async", "git");
    timings.ran(reply, ms(900));
    for n in 0..70 {
        timings.ran(hook, ms(n));
    }
    assert_eq!(timings.runs.len(), RUNS);
    assert_eq!(timings.runs.front(), Some(&(hook, ms(6))));
    let of_hook = timings.stats.get(hook).map(|stat| (stat.count, stat.total, stat.slowest));
    assert_eq!(of_hook, Some((70, ms(2415), ms(69))));
    assert_eq!(timings.warnings, ["psh: hook cd from a:1 took 51.00 ms (timings)"]);
}
