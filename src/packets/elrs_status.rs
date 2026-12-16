use crate::packets::CrsfPacket;
use crate::packets::PacketType;
use crate::CrsfParsingError;
use heapless::String;

/// Upper bound for the warning message, matching [`super::FlightMode`].
/// The message is bounded by the CRSF frame size anyway.
const MAX_MSG_LEN: usize = 59;

/// Represents an ELRS Status packet (0x2E).
///
/// Sent by the ExpressLRS transmitter to report link packet counters, the
/// Lua warning flags and a human-readable warning message (e.g. model match
/// or armed state). See `elrsStatusParameter` in ExpressLRS `CRSFParameters.h`.
///
/// Payload layout (after the extended-header destination/source bytes):
/// `pkts_bad: u8`, `pkts_good: u16` (big-endian), `flags: u8`, `msg` (NUL-terminated).
#[derive(Clone, Debug, PartialEq)]
pub struct ElrsStatus {
    /// Destination address of the extended header (e.g. `0xEF` ELRS Lua).
    pub dst_addr: u8,
    /// Source address of the extended header (e.g. `0xEE` CRSF transmitter).
    pub src_addr: u8,
    /// Count of bad (CRC-failed) packets.
    pub pkts_bad: u8,
    /// Count of good packets.
    pub pkts_good: u16,
    /// Lua warning flags (connected / model match / armed / error bits).
    pub flags: u8,
    /// Warning message, NUL-terminated on the wire.
    msg: String<MAX_MSG_LEN>,
}

impl ElrsStatus {
    /// Returns the warning message as a string slice.
    pub fn msg(&self) -> &str {
        self.msg.as_str()
    }
}

#[cfg(feature = "defmt")]
impl defmt::Format for ElrsStatus {
    fn format(&self, fmt: defmt::Formatter) {
        defmt::write!(
            fmt,
            "ElrsStatus {{ dst_addr: {=u8}, src_addr: {=u8}, pkts_bad: {=u8}, pkts_good: {=u16}, flags: {=u8}, msg: {} }}",
            self.dst_addr,
            self.src_addr,
            self.pkts_bad,
            self.pkts_good,
            self.flags,
            self.msg()
        )
    }
}

impl CrsfPacket for ElrsStatus {
    const PACKET_TYPE: PacketType = PacketType::ElrsStatus;
    // dst, src, pkts_bad, pkts_good (2), flags, and a minimal empty NUL msg.
    const MIN_PAYLOAD_SIZE: usize = 2 + 1 + 2 + 1 + 1;

    fn from_bytes(data: &[u8]) -> Result<Self, CrsfParsingError> {
        if data.len() < Self::MIN_PAYLOAD_SIZE {
            return Err(CrsfParsingError::InvalidPayloadLength);
        }
        let msg = &data[6..];
        let null_pos = msg.iter().position(|&b| b == 0).unwrap_or(msg.len());
        let s = core::str::from_utf8(&msg[..null_pos])
            .map_err(|_error| CrsfParsingError::InvalidPayload)?;
        let mut msg_str = String::new();
        msg_str
            .push_str(s)
            .map_err(|_error| CrsfParsingError::InvalidPayloadLength)?;
        Ok(Self {
            dst_addr: data[0],
            src_addr: data[1],
            pkts_bad: data[2],
            pkts_good: u16::from_be_bytes([data[3], data[4]]),
            flags: data[5],
            msg: msg_str,
        })
    }

    fn to_bytes(&self, buffer: &mut [u8]) -> Result<usize, CrsfParsingError> {
        self.validate_buffer_size(buffer)?;
        let msg_bytes = self.msg.as_bytes();
        let total = 6 + msg_bytes.len() + 1; // fixed fields + msg + NUL
        if buffer.len() < total {
            return Err(CrsfParsingError::BufferOverflow);
        }
        buffer[0] = self.dst_addr;
        buffer[1] = self.src_addr;
        buffer[2] = self.pkts_bad;
        buffer[3..5].copy_from_slice(&self.pkts_good.to_be_bytes());
        buffer[5] = self.flags;
        buffer[6..6 + msg_bytes.len()].copy_from_slice(msg_bytes);
        buffer[6 + msg_bytes.len()] = 0;
        Ok(total)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::packets::Packet;
    use crate::parser::CrsfParser;

    // Reference wire frame for the model-mismatch warning, built to the
    // ExpressLRS `elrsStatusParameter` layout with CRC-8/DVB-S2 and cross-checked
    // against the Cometa CRSF reference decoder. Not a hardware capture.
    const MODEL_MISMATCH: [u8; 25] = [
        0xC8, 0x17, 0x2E, 0xEF, 0xEE, 0x02, 0x04, 0xD2, 0x05, 0x4D, 0x6F, 0x64, 0x65, 0x6C, 0x20,
        0x4D, 0x69, 0x73, 0x6D, 0x61, 0x74, 0x63, 0x68, 0x00, 0x0B,
    ];

    #[test]
    fn test_elrs_status_from_real_frame() {
        let mut parser = CrsfParser::new();
        let mut input = MODEL_MISMATCH.as_slice();
        let packet = parser.next_packet(&mut input).unwrap().unwrap();
        match packet {
            Packet::ElrsStatus(status) => {
                assert_eq!(status.dst_addr, 0xEF);
                assert_eq!(status.src_addr, 0xEE);
                assert_eq!(status.pkts_bad, 2);
                assert_eq!(status.pkts_good, 1234);
                assert_eq!(status.flags, 0x05); // CONNECTED | MODEL_MATCH
                assert_eq!(status.msg(), "Model Mismatch");
            }
            other => panic!("expected ElrsStatus, got {other:?}"),
        }
    }

    #[test]
    fn test_elrs_status_round_trip() {
        let mut msg = String::new();
        msg.push_str("[ ! Armed ! ]").unwrap();
        let status = ElrsStatus {
            dst_addr: 0xEF,
            src_addr: 0xEE,
            pkts_bad: 23,
            pkts_good: 300,
            flags: 0x09, // CONNECTED | ISARMED
            msg,
        };
        let mut buffer = [0u8; 64];
        let len = status.to_bytes(&mut buffer).unwrap();
        assert_eq!(len, 6 + "[ ! Armed ! ]".len() + 1);
        let decoded = ElrsStatus::from_bytes(&buffer[..len]).unwrap();
        assert_eq!(decoded, status);
    }

    #[test]
    fn test_elrs_status_too_short() {
        let data = [0u8; 6]; // one byte short of the minimum
        assert!(matches!(
            ElrsStatus::from_bytes(&data),
            Err(CrsfParsingError::InvalidPayloadLength)
        ));
    }
}
