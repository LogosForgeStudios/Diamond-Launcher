use crate::codec::ProtoError;
use crate::crypto::{SessionKeyExchange, SessionKeys, SessionSide};
use crate::packets::{ClientIntentionPacket, KeepAlivePacket, KnownPacksPacket};
use crate::play_packets::{
    ClientboundLevelChunkWithLightPacket, ServerboundChatPacket, ServerboundMovePlayerPosRotPacket,
};
use crate::state::ConnectionState;
use crate::transport::EncryptedChannel;
use mc264_core::PROTOCOL_VERSION;
use std::io::{Cursor, Read, Write};

pub struct Protocol778Client<S> {
    pub channel: EncryptedChannel<S>,
    pub state: ConnectionState,
}

impl<S: Read + Write> Protocol778Client<S> {
    pub fn new(stream: S) -> Self {
        Self {
            channel: EncryptedChannel::new(stream),
            state: ConnectionState::Handshaking,
        }
    }

    pub fn send_intention_login(&mut self, host: &str, port: u16) -> Result<(), ProtoError> {
        let pkt = ClientIntentionPacket {
            protocol_version: PROTOCOL_VERSION as i32,
            host_name: host.to_string(),
            port,
            intention: 2,
        };
        let mut buf = Vec::new();
        pkt.write(&mut buf)?;
        self.channel.send_packet(&buf)?;
        self.state = self.state.transition(ConnectionState::Login)?;
        Ok(())
    }

    pub fn enable_encrypted_compressed_session(
        &mut self,
        client_kex: &SessionKeyExchange,
        server_public: [u8; 32],
        compression_threshold: usize,
    ) -> Result<SessionKeys, ProtoError> {
        let keys = client_kex.derive_session_keys(server_public);
        let (rx_k, rx_iv) = keys.rx_key_iv(SessionSide::Client);
        let (tx_k, tx_iv) = keys.tx_key_iv(SessionSide::Client);
        self.channel.enable_inbound_encryption(&rx_k, &rx_iv);
        self.channel.enable_outbound_encryption(&tx_k, &tx_iv);
        self.channel.enable_inbound_compression();
        self.channel.enable_outbound_compression(compression_threshold);
        Ok(keys)
    }

    pub fn enter_configuration(&mut self) -> Result<(), ProtoError> {
        self.state = self.state.transition(ConnectionState::Configuration)?;
        Ok(())
    }

    pub fn send_known_packs_26_4(&mut self) -> Result<(), ProtoError> {
        let pkt = KnownPacksPacket::core_26_4();
        let mut buf = Vec::new();
        pkt.write(&mut buf)?;
        self.channel.send_packet(&buf)
    }

    pub fn enter_play(&mut self) -> Result<(), ProtoError> {
        self.state = self.state.transition(ConnectionState::Play)?;
        Ok(())
    }

    pub fn send_keep_alive(&mut self, id: i64) -> Result<(), ProtoError> {
        let mut buf = Vec::new();
        KeepAlivePacket { id }.write(&mut buf)?;
        self.channel.send_packet(&buf)
    }

    pub fn send_move_player(&mut self, pkt: &ServerboundMovePlayerPosRotPacket) -> Result<(), ProtoError> {
        let mut buf = Vec::new();
        pkt.write(&mut buf)?;
        self.channel.send_packet(&buf)
    }

    pub fn send_chat(&mut self, pkt: &ServerboundChatPacket) -> Result<(), ProtoError> {
        let mut buf = Vec::new();
        pkt.write(&mut buf)?;
        self.channel.send_packet(&buf)
    }

    pub fn recv_chunk_with_light(&mut self) -> Result<ClientboundLevelChunkWithLightPacket, ProtoError> {
        let raw = self.channel.recv_packet()?;
        ClientboundLevelChunkWithLightPacket::read(&mut Cursor::new(&raw))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play_packets::LightUpdateData;
    use std::net::{TcpListener, TcpStream};
    use std::thread;

    #[test]
    fn live_loopback_tcp_full_5_state_protocol_778_handshake_config_and_play() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();

        let client_kex = SessionKeyExchange::from_secret_bytes(SessionSide::Client, "mc264", [0x11; 32]);
        let server_kex = SessionKeyExchange::from_secret_bytes(SessionSide::Server, "mc264", [0x22; 32]);
        let client_pub = client_kex.public_key_bytes();
        let server_pub = server_kex.public_key_bytes();

        let server_handle = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut ch = EncryptedChannel::new(stream);

            let raw_int = ch.recv_packet().unwrap();
            let intention = ClientIntentionPacket::read(&mut Cursor::new(&raw_int)).unwrap();
            assert_eq!(intention.protocol_version, 778);

            let keys = server_kex.derive_session_keys(client_pub);
            let (rx_k, rx_iv) = keys.rx_key_iv(SessionSide::Server);
            let (tx_k, tx_iv) = keys.tx_key_iv(SessionSide::Server);
            ch.enable_inbound_encryption(&rx_k, &rx_iv);
            ch.enable_outbound_encryption(&tx_k, &tx_iv);
            ch.enable_inbound_compression();
            ch.enable_outbound_compression(64);

            let raw_packs = ch.recv_packet().unwrap();
            let packs = KnownPacksPacket::read(&mut Cursor::new(&raw_packs)).unwrap();
            assert_eq!(packs, KnownPacksPacket::core_26_4());

            let chunk = ClientboundLevelChunkWithLightPacket {
                chunk_x: 0,
                chunk_z: 0,
                heightmaps: vec![(1, vec![0x5555_5555_5555_5555; 8])],
                section_data: vec![0xAB; 128],
                light: LightUpdateData {
                    sky_y_mask: vec![1],
                    block_y_mask: vec![0],
                    empty_sky_y_mask: vec![0],
                    empty_block_y_mask: vec![1],
                    sky_updates: vec![vec![0xFF; 64]],
                    block_updates: vec![],
                },
            };
            let mut cbuf = Vec::new();
            chunk.write(&mut cbuf).unwrap();
            ch.send_packet(&cbuf).unwrap();

            let raw_mv = ch.recv_packet().unwrap();
            let mv = ServerboundMovePlayerPosRotPacket::read(&mut Cursor::new(&raw_mv)).unwrap();
            assert_eq!(mv.y, 80.0);

            let raw_chat = ch.recv_packet().unwrap();
            let chat = ServerboundChatPacket::read(&mut Cursor::new(&raw_chat)).unwrap();
            assert_eq!(chat.message, "hello 26.4 deep freeze");
        });

        let stream = TcpStream::connect(addr).unwrap();
        let mut client = Protocol778Client::new(stream);
        client.send_intention_login("127.0.0.1", addr.port()).unwrap();
        assert_eq!(client.state, ConnectionState::Login);

        client
            .enable_encrypted_compressed_session(&client_kex, server_pub, 64)
            .unwrap();
        client.enter_configuration().unwrap();
        assert_eq!(client.state, ConnectionState::Configuration);
        client.send_known_packs_26_4().unwrap();

        client.enter_play().unwrap();
        assert_eq!(client.state, ConnectionState::Play);
        let chunk = client.recv_chunk_with_light().unwrap();
        assert_eq!(chunk.chunk_x, 0);
        assert_eq!(chunk.section_data.len(), 128);

        client
            .send_move_player(&ServerboundMovePlayerPosRotPacket {
                x: 0.5,
                y: 80.0,
                z: 0.5,
                y_rot: 0.0,
                x_rot: 0.0,
                flags: 1,
            })
            .unwrap();
        client
            .send_chat(&ServerboundChatPacket {
                message: "hello 26.4 deep freeze".into(),
                timestamp_ms: 1_765_700_000_000,
                salt: 778,
            })
            .unwrap();

        server_handle.join().unwrap();
    }
}
