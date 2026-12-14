mod app;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    eframe::run_native(
        "egui web app",
        eframe::NativeOptions::default(),
        Box::new(|cc|
            Ok(Box::new(app::MyApp::new(cc)))
        )
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {

    use eframe::wasm_bindgen::JsCast as _;

    // 浏览器控制台日志
    eframe::WebLogger::init(log::LevelFilter::Debug).ok();

    wasm_bindgen_futures::spawn_local(async {

        // 获取浏览器 document
        let document = web_sys::window()
            .expect("No window")
            .document()
            .expect("No document");

        // 获取 HTML Canvas
        let canvas = document
            .get_element_by_id("the_canvas_id")
            .expect("Canvas not found")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("Not a canvas");

        // 创建 WebRunner
        let runner = eframe::WebRunner::new();

        // 启动 egui
        let result = runner
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| {
                    Ok(Box::new(app::MyApp::new(cc)))
                }),
            )
            .await;

        if let Err(err) = result {
            panic!("Failed to start eframe: {err:?}");
        }
    });
}