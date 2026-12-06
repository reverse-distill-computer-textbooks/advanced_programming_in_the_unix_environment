const EVENTS: [&str; 5] = ["a", "bc", "INTR", "BLOCK", "EOF"];

fn run(trace: &[&str], size: usize) -> (&'static str, String) {
    let mut data = String::new();
    let mut status = if size == 0 { "complete" } else { "pending" };
    for &event in trace {
        if status == "complete" || status == "short_eof" { break; }
        status = match event {
            "EOF" => "short_eof",
            "BLOCK" => "waiting",
            "INTR" => "pending",
            payload => {
                let n = payload.len().min(size - data.len());
                data.push_str(&payload[..n]);
                if data.len() == size { "complete" } else { "pending" }
            }
        };
    }
    (status, data)
}

fn oracle(trace: &[&str], size: usize) -> (&'static str, String) {
    if size == 0 { return ("complete", String::new()); }
    let end = trace.iter().position(|&e| e=="EOF").unwrap_or(trace.len());
    let mut useful = trace[..end].iter().copied()
        .filter(|e| !matches!(*e, "INTR" | "BLOCK"))
        .collect::<String>();
    if useful.len() >= size { useful.truncate(size); return ("complete",useful); }
    if end < trace.len() { return ("short_eof",useful); }
    (if trace.last()==Some(&"BLOCK") { "waiting" } else { "pending" },useful)
}

fn check() -> usize {
    let mut count = 0;
    for n in 0..=6 {
        for mut code in 0..5usize.pow(n) {
            let mut trace = vec![""; n as usize];
            for event in &mut trace {
                *event = EVENTS[code % EVENTS.len()]; code /= EVENTS.len();
            }
            for size in 0..4 {
                assert_eq!(run(&trace, size), oracle(&trace, size));
                count += 1;
            }
        }
    }
    count
}

fn main() {
    let examples: [(&str, &[&str]);3] = [
        ("wait", &["a", "BLOCK"]),
        ("resumed", &["a", "BLOCK", "INTR", "bc"]),
        ("eof", &["a", "EOF", "bc"]),
    ];
    for (name, trace) in examples {
        let (status, data) = run(trace, 3);
        println!("{name}={status}:{data}");
    }
    println!("exhaustive_io_cases={}", check());
}
