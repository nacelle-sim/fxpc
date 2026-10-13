//! Render the PFD to SVG without X-Plane, for checking drawings against the FCOM figures.
//! Usage: fxpc_pfd_preview OUT.svg [--pitch DEG] [--roll DEG] [--lat-g G] [--no-att] [--no-lat]
//!                                 [--other PITCH,ROLL] [--time S]
use fxpc_systems::draw::Svg;
use fxpc_systems::pfd::{Pfd, PfdInput, H, W};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(out) = args.first() else {
        eprintln!("usage: fxpc_pfd_preview OUT.svg [--pitch DEG] [--roll DEG] [--lat-g G] [--no-att] [--no-lat] [--other P,R] [--time S]");
        std::process::exit(2);
    };
    let (mut pitch, mut roll, mut lat, mut time) = (0.0f32, 0.0f32, Some(0.0f32), 20.0f64);
    let (mut att_ok, mut other) = (true, None);
    let mut i = 1;
    let num = |s: Option<&String>| s.and_then(|v| v.parse::<f32>().ok()).unwrap_or(0.0);
    while i < args.len() {
        match args[i].as_str() {
            "--pitch" => { pitch = num(args.get(i + 1)); i += 1 }
            "--roll" => { roll = num(args.get(i + 1)); i += 1 }
            "--lat-g" => { lat = Some(num(args.get(i + 1))); i += 1 }
            "--time" => { time = num(args.get(i + 1)) as f64; i += 1 }
            "--no-att" => att_ok = false,
            "--no-lat" => lat = None,
            "--other" => {
                let v: Vec<f32> = args.get(i + 1).map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
                if v.len() == 2 { other = Some((v[0], v[1])) }
                i += 1
            }
            a => { eprintln!("unknown argument {a}"); std::process::exit(2) }
        }
        i += 1;
    }
    let mut pfd = Pfd::default();
    let inp = PfdInput { time, attitude: att_ok.then_some((pitch, roll)), other_attitude: other, lat_acc_g: lat };
    // Flags flash for 9 s from when they appear: draw once at t=0 so a later --time shows the steady state.
    let _ = { let mut s = Svg::new(W, H, "B612 Mono"); pfd.draw(&mut s, &PfdInput { time: 0.0, ..inp.clone() }); };
    let mut svg = Svg::new(W, H, "B612 Mono");
    pfd.draw(&mut svg, &inp);
    std::fs::write(out, svg.finish()).expect("write SVG");
}
