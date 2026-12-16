use crate::constants;
use crate::error::CrsfParsingError;
use crate::parser::RawCrsfPacket;
use crc;

mod accel_gyro;
mod airspeed;
mod ardupilot;
mod attitude;
mod baro_altitude;
mod barometer;
mod battery;
mod commands;
mod device_information;
mod device_ping;
mod elrs_status;
mod esp_now;
mod flight_mode;
mod game;
mod gps;
mod gps_extended;
mod gps_home;
mod gps_time;
mod heartbeat;
mod link_statistics;
mod link_statistics_repeater;
mod link_statistics_rx;
mod link_statistics_tx;
mod logging;
mod magnetometer;
mod mavlink_envelope;
mod mavlink_fc;
mod mavlink_sensor;
mod parameters;
mod rc_channels_packed;
mod remote;
mod rpm;
mod temp;
mod vario;
mod voltages;
mod vtx_telemetry;

pub use accel_gyro::AccelGyro;
pub use airspeed::AirSpeed;
pub use ardupilot::ArduPilotLegacy;
pub use ardupilot::ArduPilotPassthrough;
pub use ardupilot::PassthroughStatusText;
pub use ardupilot::PassthroughTelemetryPacket;
pub use attitude::Attitude;
pub use baro_altitude::BaroAltitude;
pub use barometer::Barometer;
pub use battery::Battery;
pub use commands::BluetoothCommand;
pub use commands::CommandAck;
pub use commands::CommandPayload;
pub use commands::CommandString;
pub use commands::CrossfireCommand;
pub use commands::DirectCommands;
pub use commands::FcCommand;
pub use commands::FlowControlCommand;
pub use commands::GeneralCommand;
pub use commands::LedColor;
pub use commands::LedCommand;
pub use commands::OsdCommand;
pub use commands::RcOverWifiCommand;
pub use commands::ScreenAdditionalData;
pub use commands::ScreenCommand;
pub use commands::ScreenPopup;
pub use commands::ScreenPopupFields;
pub use commands::ScreenSelection;
pub use commands::VtxCommand;
pub use device_information::DeviceInformation;
pub use device_ping::DevicePing;
pub use elrs_status::ElrsStatus;
pub use esp_now::EspNow;
pub use flight_mode::FlightMode;
pub use game::Game;
pub use gps::Gps;
pub use gps_extended::GpsExtended;
pub use gps_home::GpsHome;
pub use gps_time::GpsTime;
pub use heartbeat::Heartbeat;
pub use link_statistics::LinkStatistics;
pub use link_statistics_repeater::LinkStatisticsRepeater;
pub use link_statistics_rx::LinkStatisticsRx;
pub use link_statistics_tx::LinkStatisticsTx;
pub use logging::Logging;
pub use magnetometer::Magnetometer;
pub use mavlink_envelope::MavlinkEnvelope;
pub use mavlink_fc::MavLinkFc;
pub use mavlink_sensor::MavLinkSensor;
pub use parameters::ParameterRead;
pub use parameters::ParameterSettingsEntry;
pub use parameters::ParameterWrite;
pub use rc_channels_packed::RcChannelsPacked;
pub use remote::Remote;
pub use rpm::Rpm;
pub use temp::Temp;
pub use vario::VariometerSensor;
pub use voltages::Voltages;
pub use vtx_telemetry::VtxTelemetry;

use num_enum::TryFromPrimitive;

/// A trait representing a deserializable CRSF packet.
pub trait CrsfPacket: Sized {
    /// The CRSF frame type identifier for this packet.
    const PACKET_TYPE: PacketType;

    /// The minimum expected length of the packet's payload in bytes.
    /// For fixed-size packets, this is the size of the known mandatory fields.
    const MIN_PAYLOAD_SIZE: usize;

    /// Creates a packet instance from a payload byte slice.
    /// Reject truncated mandatory fields and ignore unknown trailing extension fields.
    /// Known optional fields must be decoded according to the packet layout.
    fn from_bytes(data: &[u8]) -> Result<Self, CrsfParsingError>;
    fn to_bytes(&self, buffer: &mut [u8]) -> Result<usize, CrsfParsingError>;

    fn validate_buffer_size(&self, buffer: &[u8]) -> Result<(), CrsfParsingError> {
        if buffer.len() < Self::MIN_PAYLOAD_SIZE {
            return Err(CrsfParsingError::BufferOverflow);
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Packet {
    ArduPilotPassthrough(ArduPilotPassthrough),
    ArduPilotLegacy(ArduPilotLegacy),
    LinkStatistics(LinkStatistics),
    LinkStatisticsRepeater(LinkStatisticsRepeater),
    LinkStatisticsRx(LinkStatisticsRx),
    LinkStatisticsTx(LinkStatisticsTx),
    RCChannels(RcChannelsPacked),
    Gps(Gps),
    GpsTime(GpsTime),
    GpsExtended(GpsExtended),
    GpsHome(GpsHome),
    Vario(VariometerSensor),
    Battery(Battery),
    AirSpeed(AirSpeed),
    Barometer(Barometer),
    Magnetometer(Magnetometer),
    AccelGyro(AccelGyro),
    BaroAltitude(BaroAltitude),
    Rpm(Rpm),
    Temp(Temp),
    Voltages(Voltages),
    VtxTelemetry(VtxTelemetry),
    FlightMode(FlightMode),
    Heartbeat(Heartbeat),
    EspNow(EspNow),
    MavlinkEnvelope(MavlinkEnvelope),
    MavLinkFc(MavLinkFc),
    MavLinkSensor(MavLinkSensor),
    Remote(Remote),
    Attitude(Attitude),
    DeviceInformation(DeviceInformation),
    DevicePing(DevicePing),
    ParameterSettingsEntry(ParameterSettingsEntry),
    ParameterRead(ParameterRead),
    ParameterWrite(ParameterWrite),
    Game(Game),
    ElrsStatus(ElrsStatus),
    NotImlemented(PacketType, usize),
    Commands(DirectCommands),
    Logging(Logging),
}

impl Packet {
    pub fn parse(raw_packet: &RawCrsfPacket<'_>) -> Result<Packet, CrsfParsingError> {
        let packet_type = PacketType::try_from_primitive(raw_packet.raw_packet_type())
            .map_err(|_error| CrsfParsingError::UnexpectedPacketType(raw_packet.raw_packet_type()))?;

        let data = raw_packet.payload();
        match packet_type {
            ArduPilotPassthrough::PACKET_TYPE => Ok(Self::ArduPilotPassthrough(
                ArduPilotPassthrough::from_bytes(data)?,
            )),
            ArduPilotLegacy::PACKET_TYPE => {
                Ok(Self::ArduPilotLegacy(ArduPilotLegacy::from_bytes(data)?))
            }
            LinkStatistics::PACKET_TYPE => {
                Ok(Self::LinkStatistics(LinkStatistics::from_bytes(data)?))
            }
            LinkStatisticsRepeater::PACKET_TYPE => Ok(Self::LinkStatisticsRepeater(
                LinkStatisticsRepeater::from_bytes(data)?,
            )),
            LinkStatisticsTx::PACKET_TYPE => {
                Ok(Self::LinkStatisticsTx(LinkStatisticsTx::from_bytes(data)?))
            }
            LinkStatisticsRx::PACKET_TYPE => {
                Ok(Self::LinkStatisticsRx(LinkStatisticsRx::from_bytes(data)?))
            }
            RcChannelsPacked::PACKET_TYPE => {
                Ok(Self::RCChannels(RcChannelsPacked::from_bytes(data)?))
            }
            Gps::PACKET_TYPE => Ok(Self::Gps(Gps::from_bytes(data)?)),
            GpsTime::PACKET_TYPE => Ok(Self::GpsTime(GpsTime::from_bytes(data)?)),
            GpsExtended::PACKET_TYPE => Ok(Self::GpsExtended(GpsExtended::from_bytes(data)?)),
            GpsHome::PACKET_TYPE => Ok(Self::GpsHome(GpsHome::from_bytes(data)?)),
            AirSpeed::PACKET_TYPE => Ok(Self::AirSpeed(AirSpeed::from_bytes(data)?)),
            Barometer::PACKET_TYPE => Ok(Self::Barometer(Barometer::from_bytes(data)?)),
            Magnetometer::PACKET_TYPE => Ok(Self::Magnetometer(Magnetometer::from_bytes(data)?)),
            AccelGyro::PACKET_TYPE => Ok(Self::AccelGyro(AccelGyro::from_bytes(data)?)),
            BaroAltitude::PACKET_TYPE => Ok(Self::BaroAltitude(BaroAltitude::from_bytes(data)?)),
            Battery::PACKET_TYPE => Ok(Self::Battery(Battery::from_bytes(data)?)),
            FlightMode::PACKET_TYPE => Ok(Self::FlightMode(FlightMode::from_bytes(data)?)),
            Rpm::PACKET_TYPE => Ok(Self::Rpm(Rpm::from_bytes(data)?)),
            Temp::PACKET_TYPE => Ok(Self::Temp(Temp::from_bytes(data)?)),
            Voltages::PACKET_TYPE => Ok(Self::Voltages(Voltages::from_bytes(data)?)),
            VtxTelemetry::PACKET_TYPE => Ok(Self::VtxTelemetry(VtxTelemetry::from_bytes(data)?)),
            VariometerSensor::PACKET_TYPE => Ok(Self::Vario(VariometerSensor::from_bytes(data)?)),
            EspNow::PACKET_TYPE => Ok(Self::EspNow(EspNow::from_bytes(data)?)),
            Heartbeat::PACKET_TYPE => Ok(Self::Heartbeat(Heartbeat::from_bytes(data)?)),
            MavLinkFc::PACKET_TYPE => Ok(Self::MavLinkFc(MavLinkFc::from_bytes(data)?)),
            MavLinkSensor::PACKET_TYPE => Ok(Self::MavLinkSensor(MavLinkSensor::from_bytes(data)?)),
            Remote::PACKET_TYPE => Ok(Self::Remote(Remote::from_bytes(data)?)),
            Attitude::PACKET_TYPE => Ok(Self::Attitude(Attitude::from_bytes(data)?)),
            DevicePing::PACKET_TYPE => Ok(Self::DevicePing(DevicePing::from_bytes(data)?)),
            ParameterSettingsEntry::PACKET_TYPE => Ok(Self::ParameterSettingsEntry(
                ParameterSettingsEntry::from_bytes(data)?,
            )),
            ParameterRead::PACKET_TYPE => Ok(Self::ParameterRead(ParameterRead::from_bytes(data)?)),
            ParameterWrite::PACKET_TYPE => {
                Ok(Self::ParameterWrite(ParameterWrite::from_bytes(data)?))
            }
            Game::PACKET_TYPE => Ok(Self::Game(Game::from_bytes(data)?)),
            ElrsStatus::PACKET_TYPE => Ok(Self::ElrsStatus(ElrsStatus::from_bytes(data)?)),
            DeviceInformation::PACKET_TYPE => Ok(Self::DeviceInformation(
                DeviceInformation::from_bytes(data)?,
            )),

            MavlinkEnvelope::PACKET_TYPE => {
                Ok(Self::MavlinkEnvelope(MavlinkEnvelope::from_bytes(data)?))
            }
            DirectCommands::PACKET_TYPE => Ok(Self::Commands(DirectCommands::from_bytes(data)?)),
            Logging::PACKET_TYPE => Ok(Self::Logging(Logging::from_bytes(data)?)),
            _ => Ok(Packet::NotImlemented(
                packet_type,
                raw_packet.payload().len(),
            )),
        }
    }
}

#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, num_enum::TryFromPrimitive)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum PacketType {
    Gps = 0x02,
    GpsTime = 0x03,
    GpsExtended = 0x06,
    Vario = 0x07,
    BatterySensor = 0x08,
    BaroAltitude = 0x09,
    AirSpeed = 0x0A,
    Rpm = 0x0C,
    Temp = 0x0D,
    Voltages = 0x0E,
    VtxTelemetry = 0x10,
    Barometer = 0x11,
    Magnetometer = 0x12,
    AccelGyro = 0x13,
    Heartbeat = 0x0B,
    LinkStatistics = 0x14,
    LinkStatisticsRepeater = 0x15,
    RcChannelsPacked = 0x16,
    SubsetRcChannelsPacked = 0x17,
    LinkStatisticsRx = 0x1C,
    LinkStatisticsTx = 0x1D,
    Attitude = 0x1E,
    MavLinkFc = 0x1F,
    FlightMode = 0x21,
    EspNow = 0x22,
    GpsHome = 0x23,
    DevicePing = 0x28,
    DeviceInfo = 0x29,
    ParameterSettingsEntry = 0x2B,
    ParameterRead = 0x2C,
    ParameterWrite = 0x2D,
    ElrsStatus = 0x2E,
    Command = 0x32,
    Logging = 0x34,
    RadioId = 0x3A,
    KissRequest = 0x78,
    KissResponse = 0x79,
    MspRequest = 0x7A,
    MspResponse = 0x7B,
    MspWrite = 0x7C,
    ArdupilotLegacy = 0x7F,
    ArdupilotResponse = 0x80,
    MavlinkEnvelope = 0xAA,
    MavLinkSensor = 0xAC,
    Game = 0x3C,
}

impl PacketType {
    /// Whether this frame includes destination and origin bytes after its type.
    ///
    /// Logging, ArduPilot legacy/passthrough and MAVLink envelope frames use
    /// short headers despite their type values being at least 0x28.
    pub fn is_extended(self) -> bool {
        // Keep this exhaustive so new types require an explicit header choice.
        // In particular, future mLRS variants (0x81/0x82) need short headers:
        // 0x81's 0x4F/0x57 bytes are mBridge sync, not routing addresses.
        match self {
            Self::Gps
            | Self::GpsTime
            | Self::GpsExtended
            | Self::Vario
            | Self::BatterySensor
            | Self::BaroAltitude
            | Self::AirSpeed
            | Self::Rpm
            | Self::Temp
            | Self::Voltages
            | Self::VtxTelemetry
            | Self::Barometer
            | Self::Magnetometer
            | Self::AccelGyro
            | Self::Heartbeat
            | Self::LinkStatistics
            | Self::LinkStatisticsRepeater
            | Self::RcChannelsPacked
            | Self::SubsetRcChannelsPacked
            | Self::LinkStatisticsRx
            | Self::LinkStatisticsTx
            | Self::Attitude
            | Self::MavLinkFc
            | Self::FlightMode
            | Self::EspNow
            | Self::GpsHome
            | Self::Logging
            | Self::ArdupilotLegacy
            | Self::ArdupilotResponse
            | Self::MavlinkEnvelope => false,
            Self::DevicePing
            | Self::DeviceInfo
            | Self::ParameterSettingsEntry
            | Self::ParameterRead
            | Self::ParameterWrite
            | Self::ElrsStatus
            | Self::Command
            | Self::RadioId
            | Self::KissRequest
            | Self::KissResponse
            | Self::MspRequest
            | Self::MspResponse
            | Self::MspWrite
            | Self::MavLinkSensor
            | Self::Game => true,
        }
    }
}

/// Represents all CRSF packet addresses
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, TryFromPrimitive)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[repr(u8)]
pub enum PacketAddress {
    Broadcast = 0x00,
    Cloud = 0x0E,
    Usb = 0x10,
    Bluetooth = 0x12,
    WifiReceiver = 0x13,
    VideoReceiver = 0x14,
    TbsCorePnpPro = 0x80,
    Esc1 = 0x90,
    Esc2 = 0x91,
    Esc3 = 0x92,
    Esc4 = 0x93,
    Esc5 = 0x94,
    Esc6 = 0x95,
    Esc7 = 0x96,
    Esc8 = 0x97,
    CurrentSensor = 0xC0,
    Gps = 0xC2,
    TbsBlackbox = 0xC4,
    FlightController = 0xC8,
    RaceTag = 0xCC,
    VTX = 0xCE,
    Handset = 0xEA,
    Receiver = 0xEC,
    Transmitter = 0xEE,
}

pub fn write_packet_to_buffer<T: CrsfPacket>(
    buffer: &mut [u8],
    dest: PacketAddress,
    packet: &T,
) -> Result<usize, CrsfParsingError> {
    const MAX_PAYLOAD_SIZE: usize = constants::CRSF_MAX_PACKET_SIZE - 4;
    static CRC8_DVB_S2: crc::Crc<u8> = crc::Crc::<u8>::new(&crc::CRC_8_DVB_S2);
    let mut payload_buf = [0u8; MAX_PAYLOAD_SIZE];

    let payload_size = packet.to_bytes(&mut payload_buf)?;

    let total_frame_size = payload_size + 4;
    if buffer.len() < total_frame_size {
        return Err(CrsfParsingError::BufferOverflow);
    }

    // length byte = 2 (type + crc) + payload_size
    let length_byte = (payload_size + 2) as u8;

    buffer[0] = dest as u8;
    buffer[1] = length_byte;
    buffer[2] = T::PACKET_TYPE as u8;
    buffer[3..3 + payload_size].copy_from_slice(&payload_buf[..payload_size]);

    // CRC is calculated over type and payload
    let crc_payload = &buffer[2..3 + payload_size];
    let mut digest = CRC8_DVB_S2.digest();
    digest.update(crc_payload);
    let calculated_crc = digest.finalize();

    buffer[3 + payload_size] = calculated_crc;

    Ok(total_frame_size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_codec_header<T: CrsfPacket>(payload: &[u8], extended: bool) {
        assert_eq!(
            T::PACKET_TYPE.is_extended(),
            extended,
            "{:?}",
            T::PACKET_TYPE
        );
        let packet = T::from_bytes(payload).unwrap();
        let mut buffer = [0u8; 64];
        let len =
            write_packet_to_buffer(&mut buffer, PacketAddress::FlightController, &packet).unwrap();
        // The codec owns the routing bytes when present. Framing must neither
        // insert addresses into short payloads nor duplicate extended headers.
        assert_eq!(&buffer[3..len - 1], payload, "{:?}", T::PACKET_TYPE);
        let mut parser = crate::CrsfParser::new();
        let parsed = parser
            .iter_packets(&mut &buffer[..len])
            .next()
            .unwrap()
            .unwrap();
        assert!(!matches!(parsed, Packet::NotImlemented(_, _)));
    }

    #[test]
    fn test_header_classification_matches_all_implemented_codecs() {
        macro_rules! short_codecs {
            ($($codec:ty),+ $(,)?) => {
                $(check_codec_header::<$codec>(&[0; <$codec>::MIN_PAYLOAD_SIZE], false);)+
            };
        }
        short_codecs!(
            AccelGyro,
            AirSpeed,
            Attitude,
            BaroAltitude,
            Barometer,
            Battery,
            EspNow,
            FlightMode,
            Gps,
            GpsExtended,
            GpsHome,
            GpsTime,
            Heartbeat,
            LinkStatistics,
            LinkStatisticsRepeater,
            LinkStatisticsRx,
            LinkStatisticsTx,
            Logging,
            Magnetometer,
            MavLinkFc,
            RcChannelsPacked,
            Temp,
            VariometerSensor,
            Voltages,
            VtxTelemetry,
        );
        check_codec_header::<Rpm>(&[0, 0, 0, 0], false);
        check_codec_header::<ArduPilotLegacy>(&[0xf0, 1, 2, 3, 4, 5, 6], false);
        check_codec_header::<ArduPilotPassthrough>(&[0xf0, 1, 2, 3, 4, 5, 6], false);
        check_codec_header::<MavlinkEnvelope>(&[0x21, 2, 0xfe, 0xfd], false);

        // Distinct destination/origin bytes at the start of each extended codec.
        check_codec_header::<DevicePing>(&[0xea, 0xec], true);
        check_codec_header::<ParameterRead>(&[0xea, 0xec, 2, 1], true);
        check_codec_header::<ParameterWrite>(&[0xea, 0xec, 2, 42], true);
        check_codec_header::<ParameterSettingsEntry>(&[0xea, 0xec, 2, 0, 0, 11, 0], true);
        let mut info = [0; DeviceInformation::MIN_PAYLOAD_SIZE];
        info[..2].copy_from_slice(&[0xea, 0xec]);
        check_codec_header::<DeviceInformation>(&info, true);
        check_codec_header::<Game>(&[0xea, 0xec, 1, 0, 42], true);
        check_codec_header::<Remote>(&[0xea, 0xec, 0x10, 0, 0, 0, 1, 0, 0, 0, 2], true);
        check_codec_header::<MavLinkSensor>(
            &[0xea, 0xec, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3],
            true,
        );
        let command = DirectCommands {
            dst_addr: 0xea,
            src_addr: 0xec,
            payload: commands::CommandPayload::Fc(commands::FcCommand::ForceDisarm),
        };
        let mut payload = [0; 60];
        let len = command.to_bytes(&mut payload).unwrap();
        check_codec_header::<DirectCommands>(&payload[..len], true);
    }

    #[test]
    fn test_header_classification_for_unimplemented_types() {
        assert!(!PacketType::SubsetRcChannelsPacked.is_extended());
        for packet_type in [
            PacketType::ElrsStatus,
            PacketType::KissRequest,
            PacketType::KissResponse,
            PacketType::MspRequest,
            PacketType::MspResponse,
            PacketType::MspWrite,
        ] {
            assert!(packet_type.is_extended(), "{packet_type:?}");
        }
    }

    struct MockPacket {
        payload: [u8; 2],
    }

    impl CrsfPacket for MockPacket {
        const PACKET_TYPE: PacketType = PacketType::Command;
        const MIN_PAYLOAD_SIZE: usize = 2;

        fn from_bytes(data: &[u8]) -> Result<Self, CrsfParsingError> {
            // Not needed for this test
            Ok(Self {
                payload: [data[0], data[1]],
            })
        }

        fn to_bytes(&self, buffer: &mut [u8]) -> Result<usize, CrsfParsingError> {
            buffer[..2].copy_from_slice(&self.payload);
            Ok(2)
        }
    }

    #[test]
    fn test_write_packet_to_buffer() {
        let mut buffer = [0u8; 64];
        let packet = MockPacket {
            payload: [0xAA, 0xBB],
        };
        let dest = PacketAddress::FlightController;

        let result = write_packet_to_buffer(&mut buffer, dest, &packet);

        assert!(result.is_ok());
        let bytes_written = result.unwrap();
        assert_eq!(bytes_written, 6);

        // Destination, Length, Type, Payload, CRC
        // Length = Type (1) + Payload (2) + CRC (1) = 4
        // CRC is calculated over Type and Payload
        let expected_packet: [u8; 6] = [
            dest as u8,
            4,
            MockPacket::PACKET_TYPE as u8,
            0xAA,
            0xBB,
            0x32,
        ];
        assert_eq!(&buffer[..bytes_written], &expected_packet[..]);
    }

    #[test]
    fn test_write_packet_to_buffer_overflow() {
        let mut buffer = [0u8; 5]; // Too small for a 6-byte packet
        let packet = MockPacket {
            payload: [0xAA, 0xBB],
        };
        let dest = PacketAddress::FlightController;

        let result = write_packet_to_buffer(&mut buffer, dest, &packet);

        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), CrsfParsingError::BufferOverflow);
    }
}
