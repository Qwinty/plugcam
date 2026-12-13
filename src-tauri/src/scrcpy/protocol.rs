//! scrcpy 4.1 wire protocol. It is internal to scrcpy and changes between versions, so it is
//! pinned together with the server file (see `server::SERVER_VERSION`, docs/SPEC.md 2.2).

use std::io::{self, Read};

/// `"h264"` as a big-endian u32.
pub const CODEC_H264: u32 = 0x6832_3634;
/// `"raw"`: 48 kHz, signed 16-bit little-endian stereo PCM.
pub const CODEC_RAW: u32 = 0x0072_6177;
pub const AUDIO_CODEC_DISABLED: u32 = 0;
pub const AUDIO_CODEC_ERROR: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioHeader {
    Raw,
    Disabled,
    Failed,
    Other(u32),
    Eof,
}

/// `"h265"` as a big-endian u32.
pub const CODEC_H265: u32 = 0x6832_3635;

/// The video codec the phone's encoder produces.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Codec {
    #[default]
    H264,
    H265,
}

impl Codec {
    /// The codec id of the wire protocol.
    pub fn id(self) -> u32 {
        match self {
            Codec::H264 => CODEC_H264,
            Codec::H265 => CODEC_H265,
        }
    }

    /// Recognizes a codec id from the video socket.
    pub fn from_id(id: u32) -> Option<Self> {
        match id {
            CODEC_H264 => Some(Codec::H264),
            CODEC_H265 => Some(Codec::H265),
            _ => None,
        }
    }

    /// The scrcpy server's name for it (`video_codec=…`).
    pub fn as_str(self) -> &'static str {
        match self {
            Codec::H264 => "h264",
            Codec::H265 => "h265",
        }
    }
}

impl<'de> serde::Deserialize<'de> for Codec {
    /// Unknown or malformed values fall back to H.264, so an edited settings file never breaks.
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(d)?;
        Ok(match value.as_str() {
            Some("h265" | "hevc") => Codec::H265,
            _ => Codec::H264,
        })
    }
}

const DEVICE_NAME_LEN: usize = 64;
const FLAG_SESSION: u64 = 1 << 63;
const FLAG_CONFIG: u64 = 1 << 62;
const FLAG_KEY_FRAME: u64 = 1 << 61;
const PTS_MASK: u64 = FLAG_KEY_FRAME - 1;
/// A 4K key frame at 40 Mbit/s is a few MB; anything above this is a corrupt stream.
const MAX_PACKET_SIZE: u32 = 32 << 20;
const RETAIN_PACKET_CAPACITY: usize = 1 << 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketHead {
    Session { width: u32, height: u32 },
    Config,
    Frame { pts_us: u64, key_frame: bool },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Packet {
    /// A new capture session started; the video size may have changed.
    Session { width: u32, height: u32 },
    /// Codec configuration (H.264 SPS/PPS, Annex B); the decoder needs it before the next frame.
    Config(Vec<u8>),
    /// One encoded frame (Annex B). PTS is in microseconds.
    Frame { pts_us: u64, key_frame: bool, data: Vec<u8> },
}

/// Forward tunnels only: the device writes one zero byte on the first socket so the client
/// can tell a real server from adb accepting the connection with nothing behind it.
pub fn read_dummy_byte(r: &mut impl Read) -> io::Result<()> {
    let mut b = [0u8; 1];
    r.read_exact(&mut b)
}

/// Device name, sent once on the first socket: 64 bytes of UTF-8 padded with zeros.
pub fn read_device_name(r: &mut impl Read) -> io::Result<String> {
    let mut buf = [0u8; DEVICE_NAME_LEN];
    r.read_exact(&mut buf)?;
    let end = buf.iter().position(|&b| b == 0).unwrap_or(DEVICE_NAME_LEN);
    Ok(String::from_utf8_lossy(&buf[..end]).into_owned())
}

/// Codec id, sent once at the start of each media stream.
pub fn read_codec_id(r: &mut impl Read) -> io::Result<u32> {
    let mut b = [0u8; 4];
    r.read_exact(&mut b)?;
    Ok(u32::from_be_bytes(b))
}

pub fn read_audio_header(r: &mut impl Read) -> AudioHeader {
    match read_codec_id(r) {
        Ok(CODEC_RAW) => AudioHeader::Raw,
        Ok(AUDIO_CODEC_DISABLED) => AudioHeader::Disabled,
        Ok(AUDIO_CODEC_ERROR) => AudioHeader::Failed,
        Ok(codec) => AudioHeader::Other(codec),
        Err(_) => AudioHeader::Eof,
    }
}

pub fn read_packet(r: &mut impl Read) -> io::Result<Packet> {
    let mut data = Vec::new();
    Ok(match read_packet_into(r, &mut data)? {
        PacketHead::Session { width, height } => Packet::Session { width, height },
        PacketHead::Config => Packet::Config(data),
        PacketHead::Frame { pts_us, key_frame } => Packet::Frame { pts_us, key_frame, data },
    })
}

/// Reads the next packet, replacing the contents of `buf` for media packets only.
/// A stream cut in the middle of a packet yields `UnexpectedEof`.
pub fn read_packet_into(r: &mut impl Read, buf: &mut Vec<u8>) -> io::Result<PacketHead> {
    let mut header = [0u8; 12];
    r.read_exact(&mut header)?;
    let head = u64::from_be_bytes(header[..8].try_into().unwrap());
    let tail = u32::from_be_bytes(header[8..].try_into().unwrap());

    if head & FLAG_SESSION != 0 {
        // Bytes 0-3 are flags, 4-7 the width, 8-11 the height.
        return Ok(PacketHead::Session { width: head as u32, height: tail });
    }

    if tail > MAX_PACKET_SIZE {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("packet of {tail} bytes")));
    }
    let tail = tail as usize;
    buf.resize(tail, 0);
    if buf.capacity() > 4 * RETAIN_PACKET_CAPACITY && tail <= RETAIN_PACKET_CAPACITY {
        buf.shrink_to(RETAIN_PACKET_CAPACITY);
    }
    r.read_exact(buf)?;

    if head & FLAG_CONFIG != 0 {
        Ok(PacketHead::Config)
    } else {
        Ok(PacketHead::Frame { pts_us: head & PTS_MASK, key_frame: head & FLAG_KEY_FRAME != 0 })
    }
}

/// Client-to-device messages on the control socket. Only the camera ones are needed here;
/// type numbers are from `ControlMessage.java` in scrcpy 4.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlMessage {
    SetTorch(bool),
    ZoomIn,
    ZoomOut,
}

impl ControlMessage {
    pub fn serialize(&self) -> Vec<u8> {
        match *self {
            ControlMessage::SetTorch(on) => vec![18, on as u8],
            ControlMessage::ZoomIn => vec![19],
            ControlMessage::ZoomOut => vec![20],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(w: u32, h: u32) -> Vec<u8> {
        let mut v = vec![0x80, 0, 0, 0];
        v.extend(w.to_be_bytes());
        v.extend(h.to_be_bytes());
        v
    }

    fn media(flags_and_pts: u64, data: &[u8]) -> Vec<u8> {
        let mut v = flags_and_pts.to_be_bytes().to_vec();
        v.extend((data.len() as u32).to_be_bytes());
        v.extend(data);
        v
    }

    #[test]
    fn parses_session_config_and_frames() {
        let mut s = session(1920, 1080);
        s.extend(media(FLAG_CONFIG, &[0, 0, 0, 1, 0x67]));
        s.extend(media(FLAG_KEY_FRAME | 33_333, &[0, 0, 0, 1, 0x65, 1, 2]));
        s.extend(media(66_666, &[0, 0, 0, 1, 0x41]));
        let mut r = s.as_slice();

        assert_eq!(read_packet(&mut r).unwrap(), Packet::Session { width: 1920, height: 1080 });
        assert_eq!(read_packet(&mut r).unwrap(), Packet::Config(vec![0, 0, 0, 1, 0x67]));
        assert_eq!(
            read_packet(&mut r).unwrap(),
            Packet::Frame { pts_us: 33_333, key_frame: true, data: vec![0, 0, 0, 1, 0x65, 1, 2] }
        );
        assert_eq!(
            read_packet(&mut r).unwrap(),
            Packet::Frame { pts_us: 66_666, key_frame: false, data: vec![0, 0, 0, 1, 0x41] }
        );
        assert_eq!(read_packet(&mut r).unwrap_err().kind(), io::ErrorKind::UnexpectedEof);
    }

    #[test]
    fn read_packet_into_reuses_storage_and_matches_owned_packets() {
        let mut stream = session(1920, 1080);
        stream.extend(media(FLAG_CONFIG, &[0, 0, 0, 1, 0x67]));
        stream.extend(media(FLAG_KEY_FRAME | 33_333, &[0, 0, 0, 1, 0x65, 1, 2]));
        stream.extend(media(66_666, &[0, 0, 0, 1, 0x41]));
        let mut owned = stream.as_slice();
        let mut reusable = stream.as_slice();
        let mut buf = Vec::with_capacity(16);
        let (ptr, capacity) = (buf.as_ptr(), buf.capacity());

        for _ in 0..4 {
            match (read_packet(&mut owned).unwrap(), read_packet_into(&mut reusable, &mut buf).unwrap()) {
                (Packet::Session { width, height }, PacketHead::Session { width: w, height: h }) => {
                    assert_eq!((width, height), (w, h));
                    assert!(buf.is_empty());
                }
                (Packet::Config(data), PacketHead::Config) => assert_eq!(buf, data),
                (Packet::Frame { pts_us, key_frame, data }, PacketHead::Frame { pts_us: pts, key_frame: key }) => {
                    assert_eq!((pts_us, key_frame), (pts, key));
                    assert_eq!(buf, data);
                }
                packets => panic!("packet readers differ: {packets:?}"),
            }
            assert_eq!((buf.as_ptr(), buf.capacity()), (ptr, capacity));
        }
        assert!(owned.is_empty() && reusable.is_empty());
    }

    #[test]
    fn read_packet_into_shrinks_an_oversized_buffer_on_small_payload() {
        let large = vec![0x65; 5 << 20];
        let small = vec![0x41; 1 << 20];
        let mut stream = media(FLAG_KEY_FRAME | 10, &large);
        stream.extend(media(20, &small));
        let mut reader = stream.as_slice();
        let mut buf = Vec::new();
        assert_eq!(read_packet_into(&mut reader, &mut buf).unwrap(), PacketHead::Frame { pts_us: 10, key_frame: true });
        assert!(buf.capacity() > 4 << 20);
        assert!(buf == large);
        assert_eq!(read_packet_into(&mut reader, &mut buf).unwrap(), PacketHead::Frame { pts_us: 20, key_frame: false });
        assert_eq!(buf.capacity(), 1 << 20);
        assert!(buf == small);
    }

    #[test]
    fn session_packet_with_client_resized_flag() {
        let mut s = session(1080, 1920);
        s[3] = 1;
        assert_eq!(read_packet(&mut s.as_slice()).unwrap(), Packet::Session { width: 1080, height: 1920 });
    }

    #[test]
    fn truncated_stream_is_an_error_not_a_panic() {
        let full = media(FLAG_KEY_FRAME, &[1; 100]);
        for cut in [0, 5, 11, 12, 50, 111] {
            let err = read_packet(&mut &full[..cut]).unwrap_err();
            assert_eq!(err.kind(), io::ErrorKind::UnexpectedEof, "cut at {cut}");
        }
    }

    #[test]
    fn absurd_packet_size_is_rejected() {
        let mut s = 0u64.to_be_bytes().to_vec();
        s.extend(u32::MAX.to_be_bytes());
        assert_eq!(read_packet(&mut s.as_slice()).unwrap_err().kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn device_meta() {
        let mut name = b"OnePlus PHK110".to_vec();
        name.resize(64, 0);
        name.extend(CODEC_H264.to_be_bytes());
        let mut r = name.as_slice();
        assert_eq!(read_device_name(&mut r).unwrap(), "OnePlus PHK110");
        assert_eq!(read_codec_id(&mut r).unwrap(), CODEC_H264);
    }

    #[test]
    fn audio_codec_headers() {
        for (bytes, expected) in [
            (*b"\0raw", AudioHeader::Raw),
            ([0, 0, 0, 0], AudioHeader::Disabled),
            ([0, 0, 0, 1], AudioHeader::Failed),
            (*b"opus", AudioHeader::Other(0x6f70_7573)),
        ] {
            assert_eq!(read_audio_header(&mut bytes.as_slice()), expected);
        }
        for mut truncated in [&b""[..], &b"\0ra"[..]] {
            assert_eq!(read_audio_header(&mut truncated), AudioHeader::Eof);
        }
    }

    #[test]
    fn raw_audio_packet_preserves_pts_and_pcm() {
        let pcm = [0x00, 0x80, 0xff, 0x7f, 0x00, 0x40, 0x00, 0xc0];
        let packet = media(21_333, &pcm);
        assert_eq!(
            read_packet(&mut packet.as_slice()).unwrap(),
            Packet::Frame { pts_us: 21_333, key_frame: false, data: pcm.into() }
        );
    }

    #[test]
    fn codec_ids_round_trip_and_unknown_falls_back() {
        assert_eq!(Codec::from_id(CODEC_H264), Some(Codec::H264));
        assert_eq!(Codec::from_id(CODEC_H265), Some(Codec::H265));
        assert_eq!(Codec::from_id(0x0061_7631), None);
        assert_eq!(Codec::H265.id(), CODEC_H265);
        assert_eq!(Codec::H265.as_str(), "h265");
        assert_eq!(serde_json::to_string(&Codec::H265).unwrap(), r#""h265""#);
        let c: Codec = serde_json::from_str(r#""hevc""#).unwrap();
        assert_eq!(c, Codec::H265);
        for fallback in [r#""av1""#, "null", "265", "[]"] {
            let c: Codec = serde_json::from_str(fallback).unwrap();
            assert_eq!(c, Codec::H264, "{fallback}");
        }
    }

    // Same bytes as ControlMessageReaderTest.java (scrcpy 4.1).
    #[test]
    fn control_messages_match_scrcpy() {
        assert_eq!(ControlMessage::SetTorch(true).serialize(), [18, 1]);
        assert_eq!(ControlMessage::SetTorch(false).serialize(), [18, 0]);
        assert_eq!(ControlMessage::ZoomIn.serialize(), [19]);
        assert_eq!(ControlMessage::ZoomOut.serialize(), [20]);
    }
}
