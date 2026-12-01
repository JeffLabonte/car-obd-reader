pub mod elm;
pub mod frame;
pub mod transport;

#[cfg(not(feature = "qt-ui"))]
use elm::ElmParser;
#[cfg(not(feature = "qt-ui"))]
use std::io::{self, Write};

#[cfg(feature = "qt-ui")]
mod qt_bridge;

#[cfg(feature = "qt-ui")]
fn main() {
    qt_bridge::run();
}

#[cfg(not(feature = "qt-ui"))]
fn main() {
    println!("car-obd-reader alpha");
    println!("Receive-only OBD-II/CAN monitor. Use the Qt UI for live capture.");

    let mut parser = ElmParser::default();
    if let Err(error) = parser.push(b"41 0C 1A F8\r") {
        let _ = writeln!(io::stderr(), "ELM parser error: {error}");
    }
}
