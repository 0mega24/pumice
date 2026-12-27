//! The `timings` built-in, and the times of the start, the plugins, the hooks and the segments that
//! it prints.

use std::cell::RefCell;
use std::cmp::Reverse;
use std::collections::VecDeque;
use std::io::{self, Write};
use std::rc::Rc;
use std::time::{Duration, Instant};

use mlua::{Function, Lua, Table};
use serde_json::{Value, json};

use super::write_out;
use crate::shell::{Shell, report};
use crate::sys;

/// The runs of hooks and segments that are kept.
const RUNS: usize = 64;

/// A hook or a sync segment that takes longer gets a warning.
const SLOW: Duration = Duration::from_millis(50);

/// The step that ends the start.
const FIRST: &str = "first prompt";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Hook,
    Segment,

    /// A segment that does not block the prompt, so it gets no warning.
    Async,
}

/// The runs of one hook or segment.
#[derive(Debug)]
struct Stat {
    kind: Kind,

    /// The event of a hook, the part and number of a segment, or `async`.
    name: String,

    /// The plugin or the place that registered it; the program of an async segment.
    from: String,
    count: u32,
    total: Duration,
    slowest: Duration,
    warned: bool,
}

/// A load of a plugin or an integration.
#[derive(Debug)]
struct Load {
    plugin: String,
    trigger: String,

    /// The time from the start of the shell to the load.
    at: Duration,
    took: Duration,
}

#[derive(Debug, Default)]
pub(crate) struct Timings {
    /// The start of the process.
    pub(crate) began: Option<Instant>,

    /// The steps of the start.
    steps: Vec<(&'static str, Duration)>,
    plugins: Vec<Load>,
    stats: Vec<Stat>,

    /// The last runs, each with its index in `stats`.
    runs: VecDeque<(usize, Duration)>,

    /// The lines that the next prompt shows.
    warnings: Vec<String>,
}

/// A part of the output: its name, the names of its columns, and its rows, the slowest first.
type Part = (&'static str, &'static [&'static str], Vec<Vec<Value>>);

impl Timings {
    fn elapsed(&self) -> Duration {
        self.began.map_or_default(|began| began.elapsed())
    }

    fn first(&self) -> Option<Duration> {
        self.steps.iter().find(|step| step.0 == FIRST).map(|step| step.1)
    }

    /// Records the step of the start that began at `since`. After the first prompt, the start is
    /// over.
    pub(crate) fn step(&mut self, name: &'static str, since: Instant) {
        if self.first().is_none() {
            self.steps.push((name, since.elapsed()));
        }
    }

    /// The prompt is drawn.
    pub(crate) fn drawn(&mut self) {
        if let Some(began) = self.began {
            self.step(FIRST, began);
        }
    }

    /// The index of the hook or segment, which is new when none has these names.
    fn stat(&mut self, kind: Kind, name: &str, from: &str) -> usize {
        let same = |s: &Stat| s.kind == kind && s.name == name && s.from == from;
        self.stats.iter().position(same).unwrap_or_else(|| {
            let (name, from) = (name.to_owned(), from.to_owned());
            let (count, total, slowest, warned) = Default::default();
            self.stats.push(Stat { kind, name, from, count, total, slowest, warned });
            self.stats.len() - 1
        })
    }

    fn ran(&mut self, index: usize, took: Duration) {
        let Some(stat) = self.stats.get_mut(index) else { return };
        stat.count = stat.count.saturating_add(1);
        stat.total = stat.total.saturating_add(took);
        stat.slowest = stat.slowest.max(took);
        if took > SLOW && stat.kind != Kind::Async && !stat.warned {
            stat.warned = true;
            let kind = if stat.kind == Kind::Hook { "hook" } else { "segment" };
            let (name, from, took) = (&stat.name, &stat.from, took.as_secs_f64() * 1000.0);
            self.warnings
                .push(format!("psh: {kind} {name} from {from} took {took:.2} ms (timings)"));
        }
        if self.runs.len() == RUNS {
            self.runs.pop_front();
        }
        self.runs.push_back((index, took));
    }

    /// Records the run of a hook of bash or zsh.
    pub(crate) fn hook(&mut self, event: &str, from: &str, took: Duration) {
        let index = self.stat(Kind::Hook, event, from);
        self.ran(index, took);
    }

    /// Records the reply of the command of an async segment.
    pub(crate) fn replied(&mut self, program: &str, took: Duration) {
        let index = self.stat(Kind::Async, "async", program);
        self.ran(index, took);
    }

    fn reset(&mut self) {
        for stat in &mut self.stats {
            (stat.count, stat.total, stat.slowest) = Default::default();
        }
        self.runs.clear();
    }

    fn parts(&self) -> [Part; 4] {
        let mut steps: Vec<_> = self.steps.iter().collect();
        steps.sort_by_key(|step| Reverse(step.1));
        let percent = |took: Duration| {
            let first = self.first()?.as_secs_f64();
            Some((took.as_secs_f64() / first * 10_000.0).round() / 100.0)
        };
        let steps =
            steps.iter().map(|&&(step, took)| vec![ms(took), json!(percent(took)), json!(step)]);
        let mut plugins: Vec<_> = self.plugins.iter().collect();
        plugins.sort_by_key(|load| Reverse(load.took));
        let plugins = plugins
            .iter()
            .map(|load| vec![ms(load.took), ms(load.at), json!(load.plugin), json!(load.trigger)]);
        let mut stats: Vec<_> = self.stats.iter().filter(|stat| stat.count > 0).collect();
        stats.sort_by_key(|stat| Reverse(stat.slowest));
        let of = |hooks: bool| {
            let part = stats.iter().filter(|stat| (stat.kind == Kind::Hook) == hooks);
            let row = |s: &&&Stat| {
                vec![ms(s.slowest), ms(s.total), json!(s.count), json!(s.name), json!(s.from)]
            };
            part.map(|s| row(&s)).collect()
        };
        [
            ("start", &["ms", "percent", "step"], steps.collect()),
            ("plugins", &["ms", "at_ms", "plugin", "trigger"], plugins.collect()),
            ("hooks", &["ms", "total_ms", "count", "event", "from"], of(true)),
            ("segments", &["ms", "total_ms", "count", "segment", "from"], of(false)),
        ]
    }

    fn json(&self) -> String {
        let object = |names: &[&str], row: Vec<Value>| {
            Value::Object(names.iter().map(|&name| name.to_owned()).zip(row).collect())
        };
        let mut all: serde_json::Map<_, _> = self
            .parts()
            .into_iter()
            .map(|(part, names, rows)| {
                let rows = rows.into_iter().map(|row| object(names, row)).collect();
                (part.to_owned(), Value::Array(rows))
            })
            .collect();
        let runs = self.runs.iter().filter_map(|&(index, took)| {
            let stat = self.stats.get(index)?;
            Some(json!({"from": stat.from, "ms": ms(took), "name": stat.name}))
        });
        all.insert("runs".to_owned(), runs.collect());
        let mut all = Value::Object(all);
        // The keys of the rows follow the table, which `preserve_order` would keep.
        all.sort_all_objects();
        format!("{all}\n")
    }

    /// Each part with a line of column names; the numbers are right-aligned.
    fn table(&self) -> String {
        let mut out = String::new();
        for (part, names, rows) in self.parts() {
            out.extend([part, "\n"]);
            let Some(first) = rows.first() else { continue };
            let head = names.iter().zip(first).map(|(&name, cell)| {
                if cell.is_string() { format!("  {name:<12}") } else { format!("{name:>10}") }
            });
            out.extend([head.collect::<String>().trim_end(), "\n"]);
            for row in &rows {
                let line: String = row.iter().map(cell).collect();
                out.extend([line.trim_end(), "\n"]);
            }
        }
        out
    }
}

/// Milliseconds with two decimals.
fn ms(time: Duration) -> Value {
    json!((time.as_secs_f64() * 100_000.0).round() / 100.0)
}

fn cell(value: &Value) -> String {
    match value {
        Value::String(text) => format!("  {text:<12}"),
        Value::Number(n) if n.is_f64() => format!("{:>10.2}", n.as_f64().unwrap_or_default()),
        Value::Number(n) => format!("{n:>10}", n = n.to_string()),
        Value::Null | Value::Bool(_) | Value::Array(_) | Value::Object(_) => format!("{:>10}", "-"),
    }
}

/// The functions of `host` for `timings`. A run of a hook or a segment does not grow the store.
pub(crate) fn install(lua: &Lua, host: &Table, timings: &Rc<RefCell<Timings>>) -> mlua::Result<()> {
    // The time since the start, in nanoseconds.
    let now = |t: &Timings| u64::try_from(t.elapsed().as_nanos()).unwrap_or(u64::MAX);
    let since = |t: &Timings, then: u64| t.elapsed().saturating_sub(Duration::from_nanos(then));
    let clock = Rc::clone(timings);
    host.set("now", lua.create_function(move |_, ()| Ok(now(&clock.borrow())))?)?;
    let names = Rc::clone(timings);
    let stat = move |_: &Lua, (hook, name, from): (bool, String, String)| {
        let kind = if hook { Kind::Hook } else { Kind::Segment };
        Ok(names.borrow_mut().stat(kind, &name, &from))
    };
    host.set("stat", lua.create_function(stat)?)?;
    // A draw of a segment. An error goes on with no Lua instruction between, where an interrupt
    // would fail and name that place.
    let segments = Rc::clone(timings);
    let timed = move |_: &Lua, (index, draw): (usize, Function)| {
        let then = Instant::now();
        let drawn = draw.call::<mlua::Value>(());
        segments.borrow_mut().ran(index, then.elapsed());
        drawn
    };
    host.set("timed", lua.create_function(timed)?)?;
    // The place of the caller of the function that calls `from`. In a plugin that loads, its name
    // stands for the file.
    let from = |vm: &Lua, owner: Option<String>| {
        let place = vm.inspect_stack(2, |debug| {
            let line = debug.current_line().map_or_else(String::new, |line| format!(":{line}"));
            let source = debug.source();
            // `short_src` cuts a long path; a chunk from a string has no name but that.
            let path = source.source.as_deref().and_then(|name| name.strip_prefix(['@', '=']));
            let file = path.or(source.short_src.as_deref()).unwrap_or_default();
            owner.map_or_else(|| format!("{file}{line}"), |owner| format!("plugin {owner}{line}"))
        });
        Ok(place.unwrap_or_default())
    };
    host.set("from", lua.create_function(from)?)?;
    let runs = Rc::clone(timings);
    let ran = move |_: &Lua, (index, then): (usize, u64)| {
        let mut store = runs.borrow_mut();
        let took = since(&store, then);
        store.ran(index, took);
        Ok(())
    };
    host.set("ran", lua.create_function(ran)?)?;
    let loads = Rc::clone(timings);
    let took = move |_: &Lua, (plugin, trigger, then): (String, String, u64)| {
        let mut store = loads.borrow_mut();
        let (at, took) = (Duration::from_nanos(then), since(&store, then));
        store.plugins.push(Load { plugin, trigger, at, took });
        Ok(())
    };
    host.set("took", lua.create_function(took)?)
}

/// Writes the warnings of the slow hooks and segments, unless `psh.opt.timings_warn` is off.
pub(crate) fn warn(sh: &Shell) {
    let lines = std::mem::take(&mut sh.timings.borrow_mut().warnings);
    for line in lines.iter().filter(|_| !sh.timings_quiet) {
        // A diagnostic that can not be written has nowhere else to go.
        drop(writeln!(io::stderr(), "{line}"));
    }
}

/// `timings [--json | --reset]`.
pub(super) fn timings(sh: &Shell, src: &str, offset: usize, args: &[Vec<u8>]) -> u8 {
    if !sys::is_interactive_shell() {
        report(src, offset, "timings: only in an interactive shell");
        return 1;
    }
    let text = match args {
        [] => sh.timings.borrow().table(),
        [option] if option == b"--json" => sh.timings.borrow().json(),
        [option] if option == b"--reset" => {
            sh.timings.borrow_mut().reset();
            return 0;
        }
        _ => {
            report(src, offset, "timings: usage: timings [--json | --reset]");
            return 2;
        }
    };
    write_out(src, offset, "timings", text.as_bytes())
}

#[cfg(test)]
mod tests;
