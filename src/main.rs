use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([320.0, 240.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Hello World App",
        options,
        Box::new(|_cc| Ok(Box::new(HelloWorldApp::default()))),
    )
}

struct HelloWorldApp;

impl Default for HelloWorldApp {
    fn default() -> Self {
        Self
    }
}

impl eframe::App for HelloWorldApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(50.0);
                ui.heading("Hello world");
            });
        });
    }
}
