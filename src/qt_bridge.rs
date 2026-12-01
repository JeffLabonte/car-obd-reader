use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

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
        engine.load(&QUrl::from(
            "qrc:/qt/qml/com/jefflabonte/car_obd_reader/qml/Main.qml",
        ));
    }

    if let Some(application) = application.as_mut() {
        application.exec();
    }
}
