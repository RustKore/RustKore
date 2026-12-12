//! RustKore UI Playground: a desktop shell driven by simulated data.
//!
//! Usage: `rustkore-ui-playground [--scenario <name>] [--character <id>] [--size <w>x<h>]`

mod app;
mod icons;
mod model;
mod sim;
mod source;
mod theme;
mod world;

use app::PlaygroundApp;
use sim::Scenario;

struct Options {
    scenario: Scenario,
    character: u32,
    size: [f32; 2],
}

fn parse_options() -> Result<Options, String> {
    let mut opts = Options {
        scenario: Scenario::NormalCombat,
        character: 1,
        size: [1440.0, 900.0],
    };
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--scenario" => {
                let name = args.next().ok_or("--scenario needs a name")?;
                opts.scenario = Scenario::from_name(&name)
                    .ok_or_else(|| format!("unknown scenario: {name}"))?;
            }
            "--character" => {
                let id = args.next().ok_or("--character needs an id")?;
                opts.character = id
                    .parse()
                    .map_err(|_| format!("invalid character id: {id}"))?;
            }
            "--size" => {
                let size = args.next().ok_or("--size needs WxH")?;
                let (w, h) = size
                    .split_once('x')
                    .ok_or("--size must look like 1280x800")?;
                opts.size = [
                    w.parse().map_err(|_| "invalid width")?,
                    h.parse().map_err(|_| "invalid height")?,
                ];
            }
            "--help" | "-h" => {
                println!("rustkore-ui-playground [--scenario <name>] [--character <id>] [--size <w>x<h>]");
                println!("scenarios: {}", Scenario::ALL.map(|s| s.label()).join(", "));
                std::process::exit(0);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(opts)
}

fn main() -> eframe::Result<()> {
    let opts = match parse_options() {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(2);
        }
    };
    let native = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RustKore UI Playground")
            .with_inner_size(opts.size)
            .with_min_inner_size([880.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "RustKore UI Playground",
        native,
        Box::new(move |cc| {
            Ok(Box::new(PlaygroundApp::new(
                cc,
                opts.scenario,
                opts.character,
            )))
        }),
    )
}
