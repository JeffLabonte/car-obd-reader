use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

#[derive(Default)]
pub struct MonitorStateRust;

#[cxx_qt::bridge(namespace = "car_obd_reader")]
mod qobject {
    extern "RustQt" {
        #[qobject]
        type MonitorState = super::MonitorStateRust;

        #[qinvokable]
        fn application_name(&self) -> String;
    }
}

impl qobject::MonitorState {
    fn application_name(&self) -> String {
        "car-obd-reader".to_owned()
    }
}

pub fn run() {
    let mut application = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    if let Some(engine) = engine.as_mut() {
        let qml_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("qml/Main.qml");
        let qml_path = qml_path.to_string_lossy();
        engine.load(&QUrl::from_local_file(&QString::from(qml_path.as_ref())));
    }

    if let Some(application) = application.as_mut() {
        application.exec();
    }
}
