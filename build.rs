fn main() {
    println!("cargo::rustc-check-cfg=cfg(coverage)");
    if std::env::var_os("CARGO_FEATURE_QT_UI").is_some() {
        cxx_qt_build::CxxQtBuilder::new_qml_module(
            cxx_qt_build::QmlModule::new("com.jefflabonte.car_obd_reader")
                .version(1, 0)
                .qml_file("qml/Main.qml"),
        )
        .files(["src/qt_bridge.rs"])
        .build();
    }
}
