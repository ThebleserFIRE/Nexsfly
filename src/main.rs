#![cfg_attr(windows, windows_subsystem = "windows")]
mod align; mod api; mod cfg; mod chase; mod core; mod demo; mod fx; mod jam; mod keys; mod lang; mod lists;
mod local; mod overlay; mod pc; mod room; mod shape; mod shaders; mod sound; mod stats; mod trans; mod upd; mod ui; mod video; mod word;
use eframe::egui;
fn main() -> eframe::Result {
    if !cfg!(feature = "test") && !pc::only_one() { return Ok(()) }
    let demo = std::env::args().any(|a| a == "--demo");
    let icon = { let i = image::load_from_memory(include_bytes!("../logo/icona.png")).map(|i| i.to_rgba8()).unwrap_or_default(); egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() } };
    let o = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("Nexsfly").with_app_id("nexsfly").with_inner_size([1180.0, 720.0]).with_min_inner_size([820.0, 540.0]).with_transparent(true).with_icon(icon).with_active(std::env::var_os("SCENA_FOTO").is_none()),
        vsync: true, multisampling: 0, depth_buffer: 0, stencil_buffer: 0, centered: true,
        ..Default::default()
    };
    eframe::run_native("Nexsfly", o, Box::new(move |cc| Ok(Box::new(ui::App::new(cc, crate::core::Core::new(demo))))))
}
