use std::io::{Read, Write};
use std::time::Duration;

use serialport::{DataBits, FlowControl, Parity, SerialPort, StopBits};
use thiserror::Error;

pub trait ByteTransport: Send {
    fn write_all(&mut self, data: &[u8]) -> Result<(), TransportError>;
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError>;
}

pub struct SerialTransport {
    port: Box<dyn SerialPort>,
}

impl SerialTransport {
    pub fn open(path: &str, baud_rate: u32, timeout: Duration) -> Result<Self, TransportError> {
        let port = serialport::new(path, baud_rate)
            .data_bits(DataBits::Eight)
            .flow_control(FlowControl::None)
            .parity(Parity::None)
            .stop_bits(StopBits::One)
            .timeout(timeout)
            .open()
            .map_err(|source| TransportError::Open {
                path: path.to_owned(),
                source,
            })?;
        Ok(Self { port })
    }
}

impl ByteTransport for SerialTransport {
    fn write_all(&mut self, data: &[u8]) -> Result<(), TransportError> {
        self.port.write_all(data).map_err(TransportError::Write)
    }

    fn read(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError> {
        self.port.read(buffer).map_err(TransportError::Read)
    }
}

#[derive(Debug, Error)]
pub enum TransportError {
    #[error("could not open serial device {path}: {source}")]
    Open {
        path: String,
        #[source]
        source: serialport::Error,
    },
    #[error("could not write to transport: {0}")]
    Write(#[source] std::io::Error),
    #[error("could not read from transport: {0}")]
    Read(#[source] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MemoryTransport {
        incoming: Vec<u8>,
        outgoing: Vec<u8>,
    }

    impl ByteTransport for MemoryTransport {
        fn write_all(&mut self, data: &[u8]) -> Result<(), TransportError> {
            self.outgoing.extend_from_slice(data);
            Ok(())
        }

        fn read(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError> {
            let count = buffer.len().min(self.incoming.len());
            buffer[..count].copy_from_slice(&self.incoming[..count]);
            self.incoming.drain(..count);
            Ok(count)
        }
    }

    #[test]
    fn memory_transport_round_trips_bytes() {
        let mut transport = MemoryTransport {
            incoming: b"OK\r".to_vec(),
            outgoing: Vec::new(),
        };
        transport.write_all(b"ATZ\r").unwrap();
        let mut buffer = [0; 3];
        assert_eq!(transport.read(&mut buffer).unwrap(), 3);
        assert_eq!(&buffer, b"OK\r");
        assert_eq!(transport.outgoing, b"ATZ\r");
    }
}
