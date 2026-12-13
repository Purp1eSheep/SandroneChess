mod app;
mod demo;

use app::SandroneChessApp;
use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let demo_dir = parse_demo_dir_arg();
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([960.0, 680.0])
            .with_title("桑多涅的西洋棋指導室 — Sandrone Chess Coach"),
        ..Default::default()
    };

    eframe::run_native(
        "桑多涅的西洋棋指導室 — Sandrone Chess Coach",
        native_options,
        Box::new(move |cc| Ok(Box::new(SandroneChessApp::new(cc, demo_dir)))),
    )
}

fn parse_demo_dir_arg() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--demo-dir" {
            return args.next().map(PathBuf::from);
        }
    }
    None
}
