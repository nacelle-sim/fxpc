//! fxpc_systems_probe: runs the systems core natively, without X-Plane, for the factory and the gate.
//!
//!   fxpc_systems_probe vars     CONFIG OUT.json [STATE]   every variable the systems register, with
//!                                                         reads/writes over 2 s at rest (who owns what)
//!   fxpc_systems_probe scenario CONFIG SCENARIO.toml OUT.json
//!                                                         scripted steps: set L:vars, run, check values
//!
//! The environment is a static aircraft: datarefs named in the scenario's [sim] table (or the
//! defaults below) feed the A:vars through the same mapping the plugin uses.
use std::collections::HashMap;
use std::fmt::Write as _;
use std::time::Duration;

use fxpc_systems::core::{start_state_from_name, Config, Core};
use serde::Deserialize;

const STEP: Duration = Duration::from_millis(50);

/// A parked aircraft at sea level in ISA conditions [the probe's own assumption, not upstream data].
const REST: &[(&str, f64)] = &[
    ("sim/weather/aircraft/barometer_current_pas", 101_325.0),
    ("sim/weather/aircraft/qnh_pas", 101_325.0),
    ("sim/weather/aircraft/temperature_ambient_deg_c", 15.0),
    ("sim/weather/aircraft/temperature_leadingedge_deg_c", 15.0),
    ("sim/weather/rho", 1.225),
    ("sim/flightmodel/failures/onground_any", 1.0),
    ("sim/flightmodel2/gear/on_ground", 1.0),
    ("sim/flightmodel2/gear/deploy_ratio", 1.0),
    ("sim/flightmodel/weight/m_total", 400_000.0),
    ("sim/flightmodel/position/latitude", 47.0),
];

#[derive(Deserialize)]
struct Scenario {
    name: String,
    start_state: String,
    #[serde(default)]
    sim: HashMap<String, f64>,
    step: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    #[serde(default)]
    note: String,
    /// Dataref values from this step on (e.g. ground power arriving).
    #[serde(default)]
    sim: HashMap<String, f64>,
    #[serde(default)]
    set: HashMap<String, f64>,
    #[serde(default)]
    run_s: f64,
    #[serde(default)]
    expect: HashMap<String, f64>,
}

fn json_str(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn json_num(v: f64) -> String {
    if v.is_finite() {
        format!("{v}")
    } else {
        "null".into()
    }
}

fn run(core: &mut Core, env: &HashMap<String, f64>, seconds: f64) {
    let n = (seconds / STEP.as_secs_f64()).round() as u64;
    for _ in 0..n {
        core.tick(STEP, &mut |name, _index| env.get(name).copied());
    }
}

fn load_config(path: &str) -> Config {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    Config::parse(&text).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn env_with(extra: &HashMap<String, f64>) -> HashMap<String, f64> {
    let mut env: HashMap<String, f64> = REST.iter().map(|(k, v)| (k.to_string(), *v)).collect();
    env.extend(extra.iter().map(|(k, v)| (k.clone(), *v)));
    env
}

fn cmd_vars(config: &str, out: &str, state: &str) {
    let config = load_config(config);
    let state = start_state_from_name(state).expect("unknown start state");
    let mut core = Core::new(&config, state);
    let init: Vec<f64> = core.registry.lvars.iter().map(|l| l.value).collect();
    run(&mut core, &env_with(&HashMap::new()), 2.0);
    let mut o = String::from("{\n");
    let _ = writeln!(o, "  \"start_state\": {},", json_str(&format!("{state:?}")));
    let _ = writeln!(o, "  \"ticks\": {},", core.ticks);
    o.push_str("  \"lvars\": [\n");
    let n = core.registry.lvars.len();
    for (i, l) in core.registry.lvars.iter().enumerate() {
        let _ = writeln!(
            o,
            "    {{\"name\": {}, \"init\": {}, \"value\": {}, \"reads\": {}, \"writes\": {}}}{}",
            json_str(&l.name),
            json_num(init[i]),
            json_num(l.value),
            l.reads,
            l.writes,
            if i + 1 < n { "," } else { "" }
        );
    }
    o.push_str("  ],\n  \"avars\": [\n");
    let n = core.registry.avars.len();
    for (i, (name, src, value)) in core.registry.avars.iter().enumerate() {
        let _ = writeln!(
            o,
            "    {{\"name\": {}, \"ref\": {}, \"index\": {}, \"value\": {}}}{}",
            json_str(name),
            src.dataref.as_deref().map(json_str).unwrap_or("null".into()),
            src.index.map(|i| i.to_string()).unwrap_or("null".into()),
            json_num(*value),
            if i + 1 < n { "," } else { "" }
        );
    }
    o.push_str("  ]\n}\n");
    std::fs::write(out, o).unwrap_or_else(|e| panic!("{out}: {e}"));
    eprintln!(
        "probe vars: {} L:vars, {} A:vars, start state {:?}",
        core.registry.lvars.len(),
        core.registry.avars.len(),
        state
    );
}

fn cmd_scenario(config: &str, scenario: &str, out: &str) -> bool {
    let config = load_config(config);
    let text = std::fs::read_to_string(scenario).unwrap_or_else(|e| panic!("{scenario}: {e}"));
    let sc: Scenario = toml::from_str(&text).unwrap_or_else(|e| panic!("{scenario}: {e}"));
    let state = start_state_from_name(&sc.start_state).expect("unknown start state");
    let mut core = Core::new(&config, state);
    let mut env = env_with(&sc.sim);
    let mut ok = true;
    let mut o = String::from("{\n");
    let _ = writeln!(o, "  \"name\": {},", json_str(&sc.name));
    o.push_str("  \"steps\": [\n");
    for (si, step) in sc.step.iter().enumerate() {
        env.extend(step.sim.iter().map(|(k, v)| (k.clone(), *v)));
        for (name, value) in &step.set {
            match core.registry.lvar_index(name) {
                Some(i) => core.registry.lvars[i].value = *value,
                None => {
                    eprintln!("scenario: step {si}: {name} is not a systems L:var");
                    ok = false;
                }
            }
        }
        run(&mut core, &env, step.run_s);
        let mut checks = vec![];
        let mut keys: Vec<_> = step.expect.keys().collect();
        keys.sort();
        for name in keys {
            let want = step.expect[name];
            let got = core.registry.lvar_index(name).map(|i| core.registry.lvars[i].value);
            let pass = got.is_some_and(|g| (g - want).abs() < 1e-6);
            ok &= pass;
            checks.push(format!(
                "{{\"var\": {}, \"want\": {}, \"got\": {}, \"pass\": {}}}",
                json_str(name),
                json_num(want),
                got.map(json_num).unwrap_or("null".into()),
                pass
            ));
        }
        let _ = writeln!(
            o,
            "    {{\"note\": {}, \"t\": {:.2}, \"checks\": [{}]}}{}",
            json_str(&step.note),
            core.sim_time,
            checks.join(", "),
            if si + 1 < sc.step.len() { "," } else { "" }
        );
    }
    o.push_str("  ],\n  \"final\": {");
    let finals: Vec<String> = core
        .registry
        .lvars
        .iter()
        .map(|l| format!("{}: {}", json_str(&l.name), json_num(l.value)))
        .collect();
    o.push_str(&finals.join(", "));
    let _ = writeln!(o, "}},\n  \"pass\": {ok}\n}}");
    std::fs::write(out, o).unwrap_or_else(|e| panic!("{out}: {e}"));
    ok
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("vars") if a.len() >= 4 => {
            cmd_vars(&a[2], &a[3], a.get(4).map(String::as_str).unwrap_or("Apron"))
        }
        Some("scenario") if a.len() == 5 => {
            if !cmd_scenario(&a[2], &a[3], &a[4]) {
                std::process::exit(1);
            }
        }
        _ => {
            eprintln!("usage: fxpc_systems_probe vars CONFIG OUT.json [STATE] | scenario CONFIG SCENARIO.toml OUT.json");
            std::process::exit(2);
        }
    }
}
