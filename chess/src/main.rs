use eframe::egui;
//////////////////
#[derive(Default)]
struct ChessApp {
    name: String
}

impl eframe::App for ChessApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("meow");
            ui.add(
                egui::Image::new(egui::include_image!("../assets/pieces/wK.svg"))
                    .fit_to_exact_size(egui::vec2(80.0, 80.0)),
            );
            if !self.name.is_empty() {
                ui.label(format!("it's a new app {}", self.name));
            }
        });
    }
}

///////////////////////////////////////////////////////
///////////////////////////////////////////////////////

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 680.0])
            .with_min_inner_size([720.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "evil chess",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(ChessApp{name: String::from("mew")}))
        }),
    )
}