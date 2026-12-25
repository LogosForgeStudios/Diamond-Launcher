use aes::Aes128;
use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use hkdf::Hkdf;
use hmac::{Hmac, Mac};
use rand_core::OsRng;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

type HmacSha256 = Hmac<Sha256>;

pub const SESSION_HKDF_SALT: [u8; 24] = *b"minecraft:26.4:hkdf:salt";
const BASE32_HEX_ALPHABET: &[u8; 32] = b"0123456789abcdefghijklmnopqrstuv";

pub fn java_arrays_hash_code(bytes: &[u8]) -> i32 {
    let mut result: i32 = 1;
    for &b in bytes {
        result = result.wrapping_mul(31).wrapping_add((b as i8) as i32);
    }
    result
}

#[derive(Debug, Clone)]
pub struct JavaLcg {
    seed: u64,
}

impl JavaLcg {
    const MULTIPLIER: u64 = 0x5DEECE66D;
    const ADDEND: u64 = 0xB;
    const MASK: u64 = (1u64 << 48) - 1;

    pub fn new(seed: i64) -> Self {
        Self {
            seed: ((seed as u64) ^ Self::MULTIPLIER) & Self::MASK,
        }
    }

    pub fn next(&mut self, bits: u32) -> u32 {
        self.seed = self
            .seed
            .wrapping_mul(Self::MULTIPLIER)
            .wrapping_add(Self::ADDEND)
            & Self::MASK;
        (self.seed >> (48 - bits)) as u32
    }

    pub fn next_bytes(&mut self, dst: &mut [u8]) {
        let mut i = 0;
        while i < dst.len() {
            let mut rnd = self.next(32);
            let n = (dst.len() - i).min(4);
            for _ in 0..n {
                dst[i] = (rnd & 0xFF) as u8;
                rnd >>= 8;
                i += 1;
            }
        }
    }
}

pub fn derive_iv_16(integrity_digest: &[u8]) -> [u8; 16] {
    let seed = java_arrays_hash_code(integrity_digest) as i64;
    let mut rng = JavaLcg::new(seed);
    let mut iv = [0u8; 16];
    rng.next_bytes(&mut iv);
    iv
}

pub fn derive_iv_pair(integrity_digest: &[u8]) -> ([u8; 16], [u8; 16]) {
    let seed = java_arrays_hash_code(integrity_digest) as i64;
    let mut rng = JavaLcg::new(seed);
    let mut iv_a_to_b = [0u8; 16];
    let mut iv_b_to_a = [0u8; 16];
    rng.next_bytes(&mut iv_a_to_b);
    rng.next_bytes(&mut iv_b_to_a);
    (iv_a_to_b, iv_b_to_a)
}

pub fn encode_base32_hex_25(bytes: &[u8; 25]) -> String {
    let mut out = String::with_capacity(40);
    for chunk in bytes.chunks_exact(5) {
        let v = ((chunk[0] as u64) << 32)
            | ((chunk[1] as u64) << 24)
            | ((chunk[2] as u64) << 16)
            | ((chunk[3] as u64) << 8)
            | (chunk[4] as u64);
        for shift in (0..8).rev() {
            let idx = ((v >> (shift * 5)) & 0x1F) as usize;
            out.push(BASE32_HEX_ALPHABET[idx] as char);
        }
    }
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionSide {
    Client,
    Server,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionKeys {
    pub stream_a_to_b: [u8; 16],
    pub stream_b_to_a: [u8; 16],
    pub iv_a_to_b: [u8; 16],
    pub iv_b_to_a: [u8; 16],
    pub integrity_digest: [u8; 32],
    pub sessionserver_auth_hash: String,
}

impl SessionKeys {
    pub fn tx_key_iv(&self, side: SessionSide) -> ([u8; 16], [u8; 16]) {
        match side {
            SessionSide::Client => (self.stream_a_to_b, self.iv_a_to_b),
            SessionSide::Server => (self.stream_b_to_a, self.iv_b_to_a),
        }
    }

    pub fn rx_key_iv(&self, side: SessionSide) -> ([u8; 16], [u8; 16]) {
        match side {
            SessionSide::Client => (self.stream_b_to_a, self.iv_b_to_a),
            SessionSide::Server => (self.stream_a_to_b, self.iv_a_to_b),
        }
    }
}

pub struct SessionKeyExchange {
    side: SessionSide,
    secret: StaticSecret,
    public: PublicKey,
    server_id: String,
}

impl SessionKeyExchange {
    pub fn generate(side: SessionSide, server_id: impl Into<String>) -> Self {
        let secret = StaticSecret::random_from_rng(OsRng);
        let public = PublicKey::from(&secret);
        Self {
            side,
            secret,
            public,
            server_id: server_id.into(),
        }
    }

    pub fn from_secret_bytes(
        side: SessionSide,
        server_id: impl Into<String>,
        secret_bytes: [u8; 32],
    ) -> Self {
        let secret = StaticSecret::from(secret_bytes);
        let public = PublicKey::from(&secret);
        Self {
            side,
            secret,
            public,
            server_id: server_id.into(),
        }
    }

    pub fn public_key_bytes(&self) -> [u8; 32] {
        *self.public.as_bytes()
    }

    pub fn derive_session_keys(&self, peer_public_bytes: [u8; 32]) -> SessionKeys {
        let peer_pub = PublicKey::from(peer_public_bytes);
        let shared = self.secret.diffie_hellman(&peer_pub);

        let (client_pub, server_pub) = match self.side {
            SessionSide::Client => (self.public_key_bytes(), peer_public_bytes),
            SessionSide::Server => (peer_public_bytes, self.public_key_bytes()),
        };

        let mut info = Vec::with_capacity(self.server_id.len() + 64);
        info.extend_from_slice(self.server_id.as_bytes());
        info.extend_from_slice(&client_pub);
        info.extend_from_slice(&server_pub);

        let hk = Hkdf::<Sha256>::new(Some(&SESSION_HKDF_SALT), shared.as_bytes());
        let mut okm = [0u8; 96];
        hk.expand(&info, &mut okm)
            .expect("96-byte HKDF-SHA256 expansion is valid");

        let mut stream_a_to_b = [0u8; 16];
        let mut stream_b_to_a = [0u8; 16];
        let mut integrity_key = [0u8; 32];
        let mut auth_key = [0u8; 32];
        stream_a_to_b.copy_from_slice(&okm[0..16]);
        stream_b_to_a.copy_from_slice(&okm[16..32]);
        integrity_key.copy_from_slice(&okm[32..64]);
        auth_key.copy_from_slice(&okm[64..96]);

        let mut mac = <HmacSha256 as Mac>::new_from_slice(&integrity_key).expect("HMAC key");
        mac.update(&info);
        let integrity_digest: [u8; 32] = mac.finalize().into_bytes().into();

        let (iv_a_to_b, iv_b_to_a) = derive_iv_pair(&integrity_digest);

        let mut auth_mac = <HmacSha256 as Mac>::new_from_slice(&auth_key).expect("HMAC key");
        auth_mac.update(b"authenticate;\x01");
        auth_mac.update(&info);
        let auth_bytes = auth_mac.finalize().into_bytes();
        let mut auth_25 = [0u8; 25];
        auth_25.copy_from_slice(&auth_bytes[0..25]);
        let sessionserver_auth_hash = encode_base32_hex_25(&auth_25);

        SessionKeys {
            stream_a_to_b,
            stream_b_to_a,
            iv_a_to_b,
            iv_b_to_a,
            integrity_digest,
            sessionserver_auth_hash,
        }
    }
}

pub struct Aes128Cfb8Encryptor {
    inner: cfb8::Encryptor<Aes128>,
}

impl Aes128Cfb8Encryptor {
    pub fn new(key: &[u8; 16], iv: &[u8; 16]) -> Self {
        Self {
            inner: cfb8::Encryptor::<Aes128>::new(key.into(), iv.into()),
        }
    }

    pub fn encrypt_in_place(&mut self, buf: &mut [u8]) {
        for b in buf.iter_mut() {
            let block = core::slice::from_mut(b);
            self.inner.encrypt_block_mut(block.into());
        }
    }
}

pub struct Aes128Cfb8Decryptor {
    inner: cfb8::Decryptor<Aes128>,
}

impl Aes128Cfb8Decryptor {
    pub fn new(key: &[u8; 16], iv: &[u8; 16]) -> Self {
        Self {
            inner: cfb8::Decryptor::<Aes128>::new(key.into(), iv.into()),
        }
    }

    pub fn decrypt_in_place(&mut self, buf: &mut [u8]) {
        for b in buf.iter_mut() {
            let block = core::slice::from_mut(b);
            self.inner.decrypt_block_mut(block.into());
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConnectionOptions(pub u8);

impl ConnectionOptions {
    pub const ENCRYPTION: u8 = 0x01;
    pub const COMPRESSION: u8 = 0x02;

    pub const fn has_encryption(self) -> bool {
        (self.0 & Self::ENCRYPTION) != 0
    }

    pub const fn has_compression(self) -> bool {
        (self.0 & Self::COMPRESSION) != 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineSwapPhase {
    Plaintext,
    InboundEnabledAwaitingAckFlush,
    BothDirectionsActive,
}

impl PipelineSwapPhase {
    pub fn on_server_options_received(self) -> Self {
        match self {
            Self::Plaintext => Self::InboundEnabledAwaitingAckFlush,
            other => other,
        }
    }

    pub fn on_ack_flushed_outbound(self) -> Self {
        match self {
            Self::InboundEnabledAwaitingAckFlush => Self::BothDirectionsActive,
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn java_arrays_hash_code_uses_signed_i8_bytes() {
        assert_eq!(java_arrays_hash_code(&[0xFF]), 30);
        assert_eq!(java_arrays_hash_code(&[1, 2, 3]), 30817);
        let iv1 = derive_iv_16(b"mc264-test-digest");
        let iv2 = derive_iv_16(b"mc264-test-digest");
        assert_eq!(iv1, iv2);
        assert_ne!(iv1, [0u8; 16]);
    }

    #[test]
    fn x25519_hkdf_sha256_derives_identical_bidirectional_keys_and_cfb8_roundtrips() {
        let client = SessionKeyExchange::from_secret_bytes(SessionSide::Client, "mc264-srv", [0x11; 32]);
        let server = SessionKeyExchange::from_secret_bytes(SessionSide::Server, "mc264-srv", [0x22; 32]);

        let c_keys = client.derive_session_keys(server.public_key_bytes());
        let s_keys = server.derive_session_keys(client.public_key_bytes());

        assert_eq!(c_keys, s_keys);
        assert_ne!(c_keys.stream_a_to_b, c_keys.stream_b_to_a);
        assert_ne!(c_keys.iv_a_to_b, c_keys.iv_b_to_a);
        assert_eq!(c_keys.sessionserver_auth_hash.len(), 40);

        let (tx_k, tx_iv) = c_keys.tx_key_iv(SessionSide::Client);
        let (rx_k, rx_iv) = s_keys.rx_key_iv(SessionSide::Server);
        assert_eq!((tx_k, tx_iv), (rx_k, rx_iv));

        let mut enc = Aes128Cfb8Encryptor::new(&tx_k, &tx_iv);
        let mut dec = Aes128Cfb8Decryptor::new(&rx_k, &rx_iv);
        let mut msg = b"Hello Minecraft 26.4 Protocol 778!".to_vec();
        enc.encrypt_in_place(&mut msg);
        assert_ne!(&msg, b"Hello Minecraft 26.4 Protocol 778!");
        dec.decrypt_in_place(&mut msg);
        assert_eq!(&msg, b"Hello Minecraft 26.4 Protocol 778!");
    }

    #[test]
    fn deferred_connection_options_enforces_asymmetric_swap_order() {
        let opts = ConnectionOptions(ConnectionOptions::ENCRYPTION | ConnectionOptions::COMPRESSION);
        assert!(opts.has_encryption());
        assert!(opts.has_compression());

        let phase = PipelineSwapPhase::Plaintext
            .on_server_options_received()
            .on_ack_flushed_outbound();
        assert_eq!(phase, PipelineSwapPhase::BothDirectionsActive);
    }
}
