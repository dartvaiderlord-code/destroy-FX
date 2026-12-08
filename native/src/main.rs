#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#[cfg(not(target_os="android"))]
fn main() -> eframe::Result<()> {
    eframe::run_native("Destroy FX", eframe::NativeOptions { viewport: eframe::egui::ViewportBuilder::default().with_inner_size([1100.0, 800.0]), ..Default::default() }, Box::new(|cc| Ok(Box::new(destroy_fx::Editor::new(cc)))))
}
#[cfg(target_os="android")]
fn main() {}
