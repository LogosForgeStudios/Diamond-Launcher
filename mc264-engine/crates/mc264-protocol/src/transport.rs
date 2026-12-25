use crate::codec::{ProtoError, read_varint, write_varint};
use crate::crypto::{Aes128Cfb8Decryptor, Aes128Cfb8Encryptor};
use flate2::Compression;
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use std::io::{Cursor, Read, Write};

pub fn write_framed_packet<W: Write>(
    w: &mut W,
    payload: &[u8],
    compression_threshold: Option<usize>,
) -> Result<(), ProtoError> {
    let frame = encode_frame(payload, compression_threshold)?;
    w.write_all(&frame)?;
    Ok(())
}

pub fn encode_frame(
    payload: &[u8],
    compression_threshold: Option<usize>,
) -> Result<Vec<u8>, ProtoError> {
    let mut out = Vec::new();
    if let Some(threshold) = compression_threshold {
        let mut body = Vec::new();
        if payload.len() >= threshold {
            write_varint(&mut body, payload.len() as i32)?;
            let mut enc = ZlibEncoder::new(Vec::new(), Compression::default());
            enc.write_all(payload)?;
            let compressed = enc.finish()?;
            body.extend_from_slice(&compressed);
        } else {
            write_varint(&mut body, 0)?;
            body.extend_from_slice(payload);
        }
        write_varint(&mut out, body.len() as i32)?;
        out.extend_from_slice(&body);
    } else {
        write_varint(&mut out, payload.len() as i32)?;
        out.extend_from_slice(payload);
    }
    Ok(out)
}

pub fn read_framed_packet<R: Read>(
    r: &mut R,
    compression_enabled: bool,
) -> Result<Vec<u8>, ProtoError> {
    let packet_len = read_varint(r)?.max(0) as usize;
    let mut raw = vec![0u8; packet_len];
    r.read_exact(&mut raw)?;
    decode_frame_body(&raw, compression_enabled)
}

fn decode_frame_body(raw: &[u8], compression_enabled: bool) -> Result<Vec<u8>, ProtoError> {
    if !compression_enabled {
        return Ok(raw.to_vec());
    }
    let mut cur = Cursor::new(raw);
    let data_len = read_varint(&mut cur)?.max(0) as usize;
    let remaining = &raw[cur.position() as usize..];
    if data_len == 0 {
        Ok(remaining.to_vec())
    } else {
        let mut dec = ZlibDecoder::new(remaining);
        let mut out = Vec::with_capacity(data_len);
        dec.read_to_end(&mut out)?;
        Ok(out)
    }
}

pub struct EncryptedChannel<S> {
    stream: S,
    encryptor: Option<Aes128Cfb8Encryptor>,
    decryptor: Option<Aes128Cfb8Decryptor>,
    tx_compression: Option<usize>,
    rx_compression: bool,
}

impl<S: Read + Write> EncryptedChannel<S> {
    pub fn new(stream: S) -> Self {
        Self {
            stream,
            encryptor: None,
            decryptor: None,
            tx_compression: None,
            rx_compression: false,
        }
    }

    pub fn enable_inbound_encryption(&mut self, key: &[u8; 16], iv: &[u8; 16]) {
        self.decryptor = Some(Aes128Cfb8Decryptor::new(key, iv));
    }

    pub fn enable_outbound_encryption(&mut self, key: &[u8; 16], iv: &[u8; 16]) {
        self.encryptor = Some(Aes128Cfb8Encryptor::new(key, iv));
    }

    pub fn enable_inbound_compression(&mut self) {
        self.rx_compression = true;
    }

    pub fn enable_outbound_compression(&mut self, threshold: usize) {
        self.tx_compression = Some(threshold);
    }

    pub fn send_packet(&mut self, payload: &[u8]) -> Result<(), ProtoError> {
        let mut frame = encode_frame(payload, self.tx_compression)?;
        if let Some(enc) = &mut self.encryptor {
            enc.encrypt_in_place(&mut frame);
        }
        self.stream.write_all(&frame)?;
        self.stream.flush()?;
        Ok(())
    }

    fn read_decrypted_byte(&mut self) -> Result<u8, ProtoError> {
        let mut b = [0u8; 1];
        self.stream.read_exact(&mut b)?;
        if let Some(dec) = &mut self.decryptor {
            dec.decrypt_in_place(&mut b);
        }
        Ok(b[0])
    }

    pub fn recv_packet(&mut self) -> Result<Vec<u8>, ProtoError> {
        let mut packet_len: i32 = 0;
        let mut shift = 0u32;
        loop {
            let byte = self.read_decrypted_byte()?;
            packet_len |= ((byte & 0x7F) as i32) << shift;
            if (byte & 0x80) == 0 {
                break;
            }
            shift += 7;
            if shift >= 35 {
                return Err(ProtoError::VarIntTooLong);
            }
        }
        let mut raw = vec![0u8; packet_len.max(0) as usize];
        self.stream.read_exact(&mut raw)?;
        if let Some(dec) = &mut self.decryptor {
            dec.decrypt_in_place(&mut raw);
        }
        decode_frame_body(&raw, self.rx_compression)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::LpVec3;
    use crate::crypto::{SessionKeyExchange, SessionSide};
    use crate::packets::{
        ClientIntentionPacket, ClientboundAddEntityMotionPacket, KnownPacksPacket,
    };
    use std::net::{TcpListener, TcpStream};
    use std::thread;

    #[test]
    fn loopback_tcp_round_trips_uncompressed_intention_and_zlib_play_motion() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().unwrap();

        let server = thread::spawn(move || {
            let (mut sock, _) = listener.accept().expect("accept");
            let raw = read_framed_packet(&mut sock, false).expect("read intention");
            let intent = ClientIntentionPacket::read(&mut Cursor::new(&raw)).unwrap();
            assert_eq!(intent.protocol_version, 778);
            assert_eq!(intent.host_name, "play.diamond.local");

            let motion = ClientboundAddEntityMotionPacket {
                entity_id: 99,
                delta: LpVec3 { x: 0.5, y: 0.25, z: -0.5 },
            };
            let mut mbytes = Vec::new();
            motion.write(&mut mbytes).unwrap();
            write_framed_packet(&mut sock, &mbytes, Some(4)).expect("write zlib motion");
        });

        let mut client = TcpStream::connect(addr).expect("connect loopback");
        let intent = ClientIntentionPacket {
            protocol_version: 778,
            host_name: "play.diamond.local".into(),
            port: 25565,
            intention: 2,
        };
        let mut ibytes = Vec::new();
        intent.write(&mut ibytes).unwrap();
        write_framed_packet(&mut client, &ibytes, None).expect("send intention");

        let resp = read_framed_packet(&mut client, true).expect("read zlib motion");
        let motion = ClientboundAddEntityMotionPacket::read(&mut Cursor::new(&resp)).unwrap();
        assert_eq!(motion.entity_id, 99);
        assert!((motion.delta.x - 0.5).abs() < 0.001);
        server.join().unwrap();
    }

    #[test]
    fn loopback_tcp_x25519_aes128_cfb8_encrypted_and_compressed_session() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
        let addr = listener.local_addr().unwrap();

        let server = thread::spawn(move || {
            let (sock, _) = listener.accept().expect("accept");
            let mut ch = EncryptedChannel::new(sock);
            let kx = SessionKeyExchange::generate(SessionSide::Server, "mc264-loopback");
            let client_pub: [u8; 32] = ch.recv_packet().unwrap().try_into().unwrap();
            ch.send_packet(&kx.public_key_bytes()).unwrap();

            let keys = kx.derive_session_keys(client_pub);
            let (tx_k, tx_iv) = keys.tx_key_iv(SessionSide::Server);
            let (rx_k, rx_iv) = keys.rx_key_iv(SessionSide::Server);
            ch.enable_outbound_encryption(&tx_k, &tx_iv);
            ch.enable_outbound_compression(8);
            ch.enable_inbound_encryption(&rx_k, &rx_iv);
            ch.enable_inbound_compression();

            let kp = KnownPacksPacket::core_26_4();
            let mut kp_bytes = Vec::new();
            kp.write(&mut kp_bytes).unwrap();
            ch.send_packet(&kp_bytes).unwrap();

            let ack = ch.recv_packet().unwrap();
            assert_eq!(ack, b"OPTIONS_APPLIED_ACK");
        });

        let sock = TcpStream::connect(addr).expect("connect");
        let mut ch = EncryptedChannel::new(sock);
        let kx = SessionKeyExchange::generate(SessionSide::Client, "mc264-loopback");
        ch.send_packet(&kx.public_key_bytes()).unwrap();
        let server_pub: [u8; 32] = ch.recv_packet().unwrap().try_into().unwrap();

        let keys = kx.derive_session_keys(server_pub);
        let (tx_k, tx_iv) = keys.tx_key_iv(SessionSide::Client);
        let (rx_k, rx_iv) = keys.rx_key_iv(SessionSide::Client);
        ch.enable_inbound_encryption(&rx_k, &rx_iv);
        ch.enable_inbound_compression();
        ch.enable_outbound_encryption(&tx_k, &tx_iv);
        ch.enable_outbound_compression(8);

        let raw_kp = ch.recv_packet().unwrap();
        let kp = KnownPacksPacket::read(&mut Cursor::new(&raw_kp)).unwrap();
        assert_eq!(kp.packs[0].version, "26.4");
        ch.send_packet(b"OPTIONS_APPLIED_ACK").unwrap();

        server.join().unwrap();
    }
}
