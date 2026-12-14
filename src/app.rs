use eframe::egui;

#[derive(Default)]
pub struct MyApp {
    name: String,
    count: i32,
}

impl MyApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for MyApp {
    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.heading("Rust eframe Web");

            ui.separator();

            ui.label("请输入名字：");

            ui.text_edit_singleline(&mut self.name);

            if ui.button("Click").clicked() {
                self.count += 1;
            }

            ui.label(format!("点击次数222：{}", self.count));

            ui.label(format!("Hello, {}", self.name));
        });
    }
}