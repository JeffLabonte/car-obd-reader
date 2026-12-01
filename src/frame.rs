use std::fmt;

use thiserror::Error;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CanFrame {
    pub timestamp_micros: u64,
    pub identifier: u32,
    pub data: Vec<u8>,
}

impl CanFrame {
    pub fn new(timestamp_micros: u64, identifier: u32, data: Vec<u8>) -> Result<Self, FrameError> {
        if identifier > 0x1fff_ffff {
            return Err(FrameError::InvalidIdentifier(identifier));
        }
        if data.len() > 8 {
            return Err(FrameError::TooMuchData(data.len()));
        }
        Ok(Self {
            timestamp_micros,
            identifier,
            data,
        })
    }

    pub fn dlc(&self) -> u8 {
        self.data.len() as u8
    }
}

impl fmt::Display for CanFrame {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:>12}  {:03X}  {:>1}  {}",
            self.timestamp_micros,
            self.identifier,
            self.dlc(),
            self.data
                .iter()
                .map(|byte| format!("{byte:02X}"))
                .collect::<Vec<_>>()
                .join(" ")
        )
    }
}

#[derive(Debug, Error, Eq, PartialEq)]
pub enum FrameError {
    #[error("CAN identifier 0x{0:X} is outside the 29-bit range")]
    InvalidIdentifier(u32),
    #[error("CAN frame contains {0} bytes; a classic CAN frame may contain at most 8")]
    TooMuchData(usize),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_classic_can_frame() {
        let frame = CanFrame::new(42, 0x7DF, vec![0x02, 0x01, 0x0C]).unwrap();
        assert_eq!(frame.dlc(), 3);
        assert_eq!(frame.to_string(), "          42  7DF  3  02 01 0C");
    }

    #[test]
    fn rejects_invalid_identifier() {
        assert_eq!(
            CanFrame::new(0, 0x2000_0000, vec![]),
            Err(FrameError::InvalidIdentifier(0x2000_0000))
        );
    }

    #[test]
    fn rejects_more_than_eight_data_bytes() {
        assert_eq!(
            CanFrame::new(0, 0, vec![0; 9]),
            Err(FrameError::TooMuchData(9))
        );
    }
}
