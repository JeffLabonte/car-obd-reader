use std::time::Duration;

use thiserror::Error;

use crate::frame::{CanFrame, FrameError};
use crate::transport::{ByteTransport, TransportError};

#[derive(Debug, Error, Eq, PartialEq)]
pub enum ElmProtocolError {
    #[error("ELM response contains invalid UTF-8")]
    InvalidUtf8,
    #[error("ELM response is incomplete")]
    IncompleteResponse,
    #[error("ELM response contains an error: {0}")]
    Device(String),
    #[error("CAN response has an odd number of hexadecimal digits")]
    OddHexDigits,
    #[error("CAN response contains invalid hexadecimal data: {0}")]
    InvalidHex(String),
    #[error("CAN response contains {0} bytes; expected at least an identifier")]
    MissingIdentifier(usize),
    #[error("invalid CAN frame: {0}")]
    InvalidFrame(#[from] FrameError),
}

#[derive(Default)]
pub struct ElmParser {
    response: Vec<u8>,
}

impl ElmParser {
    pub fn push(&mut self, bytes: &[u8]) -> Result<Vec<CanFrame>, ElmProtocolError> {
        self.response.extend_from_slice(bytes);
        let mut frames = Vec::new();
        while let Some(position) = self.response.iter().position(|byte| *byte == b'>') {
            let line = self.response.drain(..=position).collect::<Vec<_>>();
            let line = &line[..line.len() - 1];
            let line = std::str::from_utf8(line).map_err(|_| ElmProtocolError::InvalidUtf8)?;
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            if let Some(error) = line.strip_prefix("ERROR") {
                return Err(ElmProtocolError::Device(error.trim().to_owned()));
            }
            if line == "NO DATA" || line == "STOPPED" {
                continue;
            }
            frames.push(parse_can_line(line)?);
        }
        Ok(frames)
    }

    pub fn finish(&mut self) -> Result<Vec<CanFrame>, ElmProtocolError> {
        if self.response.iter().all(u8::is_ascii_whitespace) {
            self.response.clear();
            Ok(Vec::new())
        } else {
            Err(ElmProtocolError::IncompleteResponse)
        }
    }
}

pub struct ElmSession<T> {
    transport: T,
    parser: ElmParser,
    timestamp_micros: u64,
}

impl<T: ByteTransport> ElmSession<T> {
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            parser: ElmParser::default(),
            timestamp_micros: 0,
        }
    }

    pub fn initialise(&mut self) -> Result<(), ElmSessionError> {
        for command in [b"ATZ\r".as_slice(), b"ATE0\r", b"ATL0\r", b"ATS0\r"] {
            self.command(command)?;
        }
        Ok(())
    }

    pub fn command(&mut self, command: &[u8]) -> Result<Vec<CanFrame>, ElmSessionError> {
        self.transport.write_all(command)?;
        let mut buffer = [0_u8; 256];
        let count = self.transport.read(&mut buffer)?;
        self.timestamp_micros = self.timestamp_micros.saturating_add(1);
        let frames = self.parser.push(&buffer[..count])?;
        self.parser.finish()?;
        Ok(frames
            .into_iter()
            .map(|mut frame| {
                frame.timestamp_micros = self.timestamp_micros;
                frame
            })
            .collect())
    }

    pub fn set_timeout(&mut self, _timeout: Duration) {}
}

#[derive(Debug, Error)]
pub enum ElmSessionError {
    #[error(transparent)]
    Transport(#[from] TransportError),
    #[error(transparent)]
    Protocol(#[from] ElmProtocolError),
}

fn parse_can_line(line: &str) -> Result<CanFrame, ElmProtocolError> {
    let tokens = line.split_whitespace().collect::<Vec<_>>();
    if tokens.is_empty() {
        return Err(ElmProtocolError::MissingIdentifier(0));
    }

    let (identifier, data) = if tokens.len() == 1 {
        let compact = tokens[0];
        if compact.len() < 3 {
            return Err(ElmProtocolError::MissingIdentifier(compact.len()));
        }
        let (identifier, data) = compact.split_at(3);
        if data.len() % 2 != 0 {
            return Err(ElmProtocolError::OddHexDigits);
        }
        (
            u32::from_str_radix(identifier, 16)
                .map_err(|_| ElmProtocolError::InvalidHex(identifier.to_owned()))?,
            (0..data.len())
                .step_by(2)
                .map(|index| {
                    u8::from_str_radix(&data[index..index + 2], 16)
                        .map_err(|_| ElmProtocolError::InvalidHex(data.to_owned()))
                })
                .collect::<Result<Vec<_>, _>>()?,
        )
    } else {
        let identifier = u32::from_str_radix(tokens[0], 16)
            .map_err(|_| ElmProtocolError::InvalidHex(tokens[0].to_owned()))?;
        let mut data = tokens[1..]
            .iter()
            .map(|token| {
                u8::from_str_radix(token, 16)
                    .map_err(|_| ElmProtocolError::InvalidHex((*token).to_owned()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let payload_len = data.len().saturating_sub(1);
        if data.first().copied().is_some_and(|length| {
            usize::from(length) == payload_len || usize::from(length) + 1 == payload_len
        }) {
            data.remove(0);
        }
        (identifier, data)
    };
    CanFrame::new(0, identifier, data).map_err(ElmProtocolError::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_can_line() {
        let mut parser = ElmParser::default();
        let frames = parser.push(b"7E8 03 41 0C 1A F8\r>").unwrap();
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].identifier, 0x7E8);
        assert_eq!(frames[0].data, vec![0x41, 0x0C, 0x1A, 0xF8]);
    }

    #[test]
    fn parses_compact_can_line() {
        let mut parser = ElmParser::default();
        let frames = parser.push(b"7DF020105\r>").unwrap();
        assert_eq!(frames[0].identifier, 0x7DF);
        assert_eq!(frames[0].data, vec![0x02, 0x01, 0x05]);
    }

    #[test]
    fn ignores_no_data() {
        let mut parser = ElmParser::default();
        assert!(parser.push(b"NO DATA\r>").unwrap().is_empty());
    }

    #[test]
    fn reports_device_errors() {
        let mut parser = ElmParser::default();
        assert_eq!(
            parser.push(b"ERROR\r>").unwrap_err(),
            ElmProtocolError::Device(String::new())
        );
    }

    #[test]
    fn reports_incomplete_response() {
        let mut parser = ElmParser::default();
        parser.push(b"41 0C").unwrap();
        assert_eq!(
            parser.finish().unwrap_err(),
            ElmProtocolError::IncompleteResponse
        );
    }

    #[test]
    fn reports_invalid_hex() {
        let mut parser = ElmParser::default();
        assert!(matches!(
            parser.push(b"GGG\r>"),
            Err(ElmProtocolError::InvalidHex(_))
        ));
    }

    #[test]
    fn reports_invalid_utf8() {
        let mut parser = ElmParser::default();
        assert_eq!(parser.push(b"\xff>"), Err(ElmProtocolError::InvalidUtf8));
    }

    #[test]
    fn reports_odd_compact_hex_digits() {
        let mut parser = ElmParser::default();
        assert_eq!(
            parser.push(b"7DF0F0\r>"),
            Err(ElmProtocolError::OddHexDigits)
        );
    }

    #[test]
    fn reports_missing_identifier() {
        let mut parser = ElmParser::default();
        assert_eq!(
            parser.push(b"7F\r>"),
            Err(ElmProtocolError::MissingIdentifier(2))
        );
    }

    #[test]
    fn parser_can_finish_without_pending_data() {
        let mut parser = ElmParser::default();
        assert!(parser.finish().unwrap().is_empty());
    }

    #[test]
    fn session_sends_initialisation_commands() {
        struct TestTransport {
            writes: Vec<Vec<u8>>,
            reads: Vec<Vec<u8>>,
        }
        impl ByteTransport for TestTransport {
            fn write_all(&mut self, data: &[u8]) -> Result<(), TransportError> {
                self.writes.push(data.to_vec());
                Ok(())
            }
            fn read(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError> {
                let data = self.reads.remove(0);
                buffer[..data.len()].copy_from_slice(&data);
                Ok(data.len())
            }
        }
        let transport = TestTransport {
            writes: Vec::new(),
            reads: vec![b">\n".to_vec(); 4],
        };
        let mut session = ElmSession::new(transport);
        session.initialise().unwrap();
        assert_eq!(session.transport.writes.len(), 4);
    }

    #[test]
    fn session_assigns_timestamps_to_frames() {
        struct TestTransport;
        impl ByteTransport for TestTransport {
            fn write_all(&mut self, _data: &[u8]) -> Result<(), TransportError> {
                Ok(())
            }

            fn read(&mut self, buffer: &mut [u8]) -> Result<usize, TransportError> {
                buffer[..13].copy_from_slice(b"7E8 03 41 0C>");
                Ok(13)
            }
        }

        let mut session = ElmSession::new(TestTransport);
        let frames = session.command(b"ATMA\r").unwrap();
        assert_eq!(frames[0].timestamp_micros, 1);
    }

    #[test]
    fn session_propagates_transport_errors() {
        struct FailingTransport;
        impl ByteTransport for FailingTransport {
            fn write_all(&mut self, _data: &[u8]) -> Result<(), TransportError> {
                Err(TransportError::Write(std::io::Error::other("write failed")))
            }

            fn read(&mut self, _buffer: &mut [u8]) -> Result<usize, TransportError> {
                unreachable!("write failure occurs first")
            }
        }

        let mut session = ElmSession::new(FailingTransport);
        assert!(matches!(
            session.command(b"ATZ\r"),
            Err(ElmSessionError::Transport(TransportError::Write(_)))
        ));
    }

    #[test]
    fn session_propagates_protocol_errors() {
        struct FailingReadTransport;
        impl ByteTransport for FailingReadTransport {
            fn write_all(&mut self, _data: &[u8]) -> Result<(), TransportError> {
                Ok(())
            }

            fn read(&mut self, _buffer: &mut [u8]) -> Result<usize, TransportError> {
                Ok(2)
            }
        }

        let mut session = ElmSession::new(FailingReadTransport);
        assert!(matches!(
            session.command(b"ATZ\r"),
            Err(ElmSessionError::Protocol(
                ElmProtocolError::IncompleteResponse
            ))
        ));
    }
}
