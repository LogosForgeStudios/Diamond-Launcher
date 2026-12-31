//! Minecraft: Java Edition 26.4 (protocol 778) login & intention protocol primitives.
//!
//! 26.4 introduced two breaking network changes in the handshake/login phase:
//! 1. **Modified Login Protocol**: encryption and compression are no longer applied immediately
//!    upon receiving `hello`/`key`/`login_compression`. Instead, the server sends connection
//!    options via `minecraft:apply_options` or `minecraft:login_finished`, the client responds
//!    with `minecraft:options_applied` or `minecraft:login_acknowledged`, and every packet sent
//!    and received *after* that acknowledgement uses the new framing settings (fixing MC-308621).
//!    Offline/cracked servers (`online-mode=false`) continue to work by leaving encryption
//!    disabled while optionally applying a compression threshold.
//! 2. **Modified `minecraft:intention` host format**: host strings extend up to 1024 characters
//!    and support URI query parameters (`<host>?key=value&flag`), `<id>@<host>` shorthand
//!    (`<host>?_id=<id>`), and SRV redirect origin (`<resolved>?_o=<original>:<port>`).

use crate::{
    Error, Result,
    buf::{Bool, Codec, Opt, Reader, StrN, UShort, Uuid, VarInt, Writer},
    packets::login::GameProfile,
};

pub const PROTOCOL_VERSION_26_4: i32 = horizon_core::version::PROTOCOL_VERSION_26_4;
pub const PROTOCOL_VERSION_26_4_1: i32 = horizon_core::version::PROTOCOL_VERSION_26_4_1;
pub const INTENTION_HOST_LIMIT_26_4: usize = horizon_core::version::INTENTION_HOST_LIMIT_26_4;

/// Connection options carried by `minecraft:apply_options` and `minecraft:login_finished` in 26.4.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConnectionOptions {
    pub enable_encryption: bool,
    pub compression_threshold: Option<i32>,
}

impl ConnectionOptions {
    pub fn encode_into(&self, w: &mut Writer) {
        w.bool(self.enable_encryption);
        w.bool(self.compression_threshold.is_some());
        if let Some(threshold) = self.compression_threshold {
            w.varint(threshold);
        }
    }

    pub fn decode_from(r: &mut Reader<'_>) -> Result<Self> {
        let enable_encryption = r.bool()?;
        let has_compression = r.bool()?;
        let compression_threshold = if has_compression {
            Some(r.varint()?)
        } else {
            None
        };
        Ok(Self {
            enable_encryption,
            compression_threshold,
        })
    }
}

/// Clientbound `minecraft:apply_options` (26.4 login state).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ApplyOptions {
    pub options: ConnectionOptions,
}

impl ApplyOptions {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        self.options.encode_into(&mut w);
        w.data
    }

    pub fn decode(payload: &[u8]) -> Result<Self> {
        if payload.len() == 1 {
            let mask = payload[0];
            return Ok(Self {
                options: ConnectionOptions {
                    enable_encryption: (mask & 0x01) != 0,
                    compression_threshold: if (mask & 0x02) != 0 { Some(0) } else { None },
                },
            });
        }
        let mut r = Reader::new(payload);
        let options = ConnectionOptions::decode_from(&mut r)?;
        if r.remaining() != 0 {
            return Err(Error::new(format!(
                "apply_options had {} trailing bytes",
                r.remaining()
            )));
        }
        Ok(Self { options })
    }
}

/// Serverbound `minecraft:options_applied` (26.4 login state, empty acknowledgement).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OptionsApplied;

impl OptionsApplied {
    pub fn encode(&self) -> Vec<u8> {
        Vec::new()
    }

    pub fn decode(payload: &[u8]) -> Result<Self> {
        if !payload.is_empty() {
            return Err(Error::new(format!(
                "options_applied had {} trailing bytes",
                payload.len()
            )));
        }
        Ok(Self)
    }
}

/// Clientbound `minecraft:login_finished` in 26.4 carrying optional deferred connection options.
#[derive(Clone, Debug, PartialEq)]
pub struct LoginFinished26_4 {
    pub profile: GameProfile,
    pub session: u128,
    pub options: Option<ConnectionOptions>,
}

impl LoginFinished26_4 {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        GameProfile::write(&self.profile, &mut w);
        Uuid::write(&self.session, &mut w);
        w.bool(self.options.is_some());
        if let Some(opts) = &self.options {
            opts.encode_into(&mut w);
        }
        w.data
    }

    pub fn decode(payload: &[u8]) -> Result<Self> {
        let mut r = Reader::new(payload);
        let profile = GameProfile::read(&mut r)?;
        let session = Uuid::read(&mut r)?;
        let options = if r.remaining() == 0 {
            None
        } else if r.remaining() == 1 {
            let mask = r.u8()?;
            if mask == 0 {
                None
            } else {
                Some(ConnectionOptions {
                    enable_encryption: (mask & 0x01) != 0,
                    compression_threshold: if (mask & 0x02) != 0 { Some(0) } else { None },
                })
            }
        } else {
            let has_opts = r.bool()?;
            if has_opts {
                Some(ConnectionOptions::decode_from(&mut r)?)
            } else {
                None
            }
        };
        if r.remaining() != 0 {
            return Err(Error::new(format!(
                "login_finished (26.4) had {} trailing bytes",
                r.remaining()
            )));
        }
        Ok(Self {
            profile,
            session,
            options,
        })
    }
}

/// Tracks active vs. pending 26.4 login encryption/compression settings so changes only take
/// effect on both directions *after* the client sends `options_applied` or `login_acknowledged`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoginOptionsStateMachine {
    pub active_encryption: bool,
    pub active_compression_threshold: Option<i32>,
    pending: Option<ConnectionOptions>,
}

impl LoginOptionsStateMachine {
    pub fn new() -> Self {
        Self::default()
    }

    /// Queue options received in `minecraft:apply_options` or `minecraft:login_finished`.
    /// Active framing remains unchanged until [`Self::acknowledge_sent`] is called.
    pub fn on_server_options(&mut self, options: ConnectionOptions) -> Result<()> {
        if self.pending.is_some() {
            return Err(Error::new(
                "received overlapping 26.4 connection options before previous acknowledgement",
            ));
        }
        self.pending = Some(options);
        Ok(())
    }

    pub fn has_pending(&self) -> bool {
        self.pending.is_some()
    }

    /// Commit pending options immediately after the client writes `options_applied` or
    /// `login_acknowledged` on the wire.
    pub fn acknowledge_sent(&mut self) -> Option<ConnectionOptions> {
        let opts = self.pending.take()?;
        if opts.enable_encryption {
            self.active_encryption = true;
        }
        if let Some(threshold) = opts.compression_threshold {
            self.active_compression_threshold = if threshold >= 0 { Some(threshold) } else { None };
        }
        Some(opts)
    }
}

/// Parsed 26.4 URI-style `minecraft:intention` host (`<host>?k=v&flag`, max 1024 chars).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntentionHost26_4 {
    pub host: String,
    pub properties: Vec<(String, Option<String>)>,
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            use std::fmt::Write;
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

fn percent_decode(input: &str) -> Result<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return Err(Error::new("incomplete percent-encoding in intention host"));
            }
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3])
                .map_err(|_| Error::new("invalid utf-8 in percent-encoding"))?;
            let val = u8::from_str_radix(hex, 16)
                .map_err(|_| Error::new("invalid hex escape in intention host"))?;
            out.push(val);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).map_err(|_| Error::new("non-utf8 decoded intention property"))
}

impl IntentionHost26_4 {
    /// Parses a user-entered server address, translating `<id>@<host>` into `<host>?_id=<id>`
    /// and decoding URI query properties.
    pub fn parse_address(raw: &str) -> Result<Self> {
        let trimmed = raw.trim();
        let (base_part, query_part) = match trimmed.split_once('?') {
            Some((h, q)) => (h, Some(q)),
            None => (trimmed, None),
        };
        let mut properties = Vec::new();
        let host = if let Some((id, actual_host)) = base_part.split_once('@') {
            if !id.is_empty() {
                properties.push(("_id".to_string(), Some(id.to_string())));
            }
            actual_host.to_string()
        } else {
            base_part.to_string()
        };
        if let Some(q) = query_part {
            for pair in q.split('&') {
                if pair.is_empty() {
                    continue;
                }
                if let Some((k, v)) = pair.split_once('=') {
                    properties.push((percent_decode(k)?, Some(percent_decode(v)?)));
                } else {
                    properties.push((percent_decode(pair)?, None));
                }
            }
        }
        Ok(Self { host, properties })
    }

    /// Attaches the reserved `_o=<original_host>:<original_port>` property for SRV redirects.
    pub fn with_srv_origin(mut self, original_host: &str, original_port: u16) -> Self {
        if !self.host.eq_ignore_ascii_case(original_host) {
            self.properties.push((
                "_o".to_string(),
                Some(format!("{original_host}:{original_port}")),
            ));
        }
        self
    }

    /// Formats the host string for the 26.4 `minecraft:intention` packet, enforcing the 1024-char limit.
    pub fn to_wire_string(&self) -> Result<String> {
        let mut out = self.host.clone();
        if !self.properties.is_empty() {
            out.push('?');
            for (idx, (k, v)) in self.properties.iter().enumerate() {
                if idx > 0 {
                    out.push('&');
                }
                out.push_str(&percent_encode(k));
                if let Some(val) = v {
                    out.push('=');
                    out.push_str(&percent_encode(val));
                }
            }
        }
        if out.chars().count() > INTENTION_HOST_LIMIT_26_4 {
            return Err(Error::new(format!(
                "26.4 intention host exceeds {} characters",
                INTENTION_HOST_LIMIT_26_4
            )));
        }
        Ok(out)
    }
}

/// Encodes a 26.4 `minecraft:intention` packet allowing up to 1024-character URI host strings.
pub fn encode_intention_26_4(host: &IntentionHost26_4, port: u16, intent: i32) -> Result<Vec<u8>> {
    encode_intention_26_4_with_protocol(host, port, intent, PROTOCOL_VERSION_26_4)
}

pub fn encode_intention_26_4_with_protocol(
    host: &IntentionHost26_4,
    port: u16,
    intent: i32,
    protocol: i32,
) -> Result<Vec<u8>> {
    let wire_host = host.to_wire_string()?;
    let mut w = Writer::new();
    w.varint(crate::ids::handshake::serverbound::INTENTION);
    w.varint(protocol);
    StrN::<INTENTION_HOST_LIMIT_26_4>::write(&wire_host, &mut w);
    UShort::write(&port, &mut w);
    VarInt::write(&intent, &mut w);
    Ok(w.data)
}

#[allow(dead_code)]
fn _codec_imports_used(_: Bool, _: Opt<VarInt>) {}


/// X.509 SubjectPublicKeyInfo (SPKI) DER prefix for an X25519 public key (OID 1.3.101.110).
pub const X25519_SPKI_PREFIX: [u8; 12] = [
    0x30, 0x2a, 0x30, 0x05, 0x06, 0x03, 0x2b, 0x65, 0x6e, 0x03, 0x21, 0x00,
];

/// Fixed 24-byte HKDF salt suffix used by Minecraft 26.4 `SessionKeyExchange`.
const HKDF_SALT_SUFFIX_LONGS: [i64; 3] = [
    3195254534265565831,
    8302438179253405948,
    6794457759077931664,
];

const SEPARATOR: u8 = b'+';
const BASE32_HEX: &[u8; 32] = b"0123456789ABCDEFGHIJKLMNOPQRSTUV";

/// Clientbound `minecraft:hello` (`EncryptionRequestPacket`) in Minecraft 26.4 (protocol 778).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncryptionRequest26_4 {
    pub salt: i64,
    pub server_id: String,
    pub public_key: Vec<u8>,
    pub should_authenticate: bool,
}

impl EncryptionRequest26_4 {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.i64(self.salt);
        StrN::<20>::write(&self.server_id, &mut w);
        crate::buf::Bytes::write(&self.public_key, &mut w);
        w.bool(self.should_authenticate);
        w.data
    }

    pub fn decode(payload: &[u8]) -> Result<Self> {
        let mut r = Reader::new(payload);
        let salt = r.i64()?;
        let server_id = StrN::<20>::read(&mut r)?;
        let public_key = crate::buf::Bytes::read(&mut r)?;
        let should_authenticate = r.bool()?;
        if r.remaining() != 0 {
            return Err(Error::new(format!(
                "26.4 encryption_request had {} trailing bytes",
                r.remaining()
            )));
        }
        Ok(Self {
            salt,
            server_id,
            public_key,
            should_authenticate,
        })
    }
}

/// Serverbound `minecraft:key` (`ClientEncryptionResponsePacket`) in Minecraft 26.4 (protocol 778).
/// Note: `signature` is written as 32 fixed raw bytes with NO VarInt length prefix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncryptionResponse26_4 {
    pub public_key: Vec<u8>,
    pub signature: [u8; 32],
}

impl EncryptionResponse26_4 {
    pub fn encode(&self) -> Vec<u8> {
        let mut w = Writer::new();
        crate::buf::Bytes::write(&self.public_key, &mut w);
        w.bytes(&self.signature);
        w.data
    }

    pub fn encode_packet(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.varint(crate::ids::login::serverbound::KEY);
        w.bytes(&self.encode());
        w.data
    }

    pub fn decode(payload: &[u8]) -> Result<Self> {
        let mut r = Reader::new(payload);
        let public_key = crate::buf::Bytes::read(&mut r)?;
        let sig_slice = r.bytes(32)?;
        let mut signature = [0u8; 32];
        signature.copy_from_slice(sig_slice);
        if r.remaining() != 0 {
            return Err(Error::new(format!(
                "26.4 encryption_response had {} trailing bytes",
                r.remaining()
            )));
        }
        Ok(Self {
            public_key,
            signature,
        })
    }
}

/// Wrap a raw 32-byte X25519 public key into 44-byte X.509 SPKI DER format.
pub fn encode_x25519_spki(raw_public_key: &[u8; 32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(44);
    out.extend_from_slice(&X25519_SPKI_PREFIX);
    out.extend_from_slice(raw_public_key);
    out
}

/// Extract the raw 32-byte X25519 public key from a 44-byte X.509 SPKI DER key.
pub fn decode_x25519_spki(der: &[u8]) -> Result<[u8; 32]> {
    if der.len() == 44 && der[..12] == X25519_SPKI_PREFIX {
        let mut raw = [0u8; 32];
        raw.copy_from_slice(&der[12..44]);
        return Ok(raw);
    }
    Err(Error::new(format!(
        "invalid X25519 X.509 SPKI public key (len={})",
        der.len()
    )))
}

// --- Pure-Rust RFC 7748 X25519 (Curve25519 Montgomery ladder, 5x51-bit limbs) ---

#[derive(Clone, Copy, Debug)]
struct Fe([u64; 5]);

const MASK51: u64 = (1u64 << 51) - 1;

impl Fe {
    const ZERO: Self = Self([0, 0, 0, 0, 0]);
    const ONE: Self = Self([1, 0, 0, 0, 0]);

    fn from_bytes(bytes: &[u8; 32]) -> Self {
        let load8 = |offset: usize| -> u64 {
            u64::from_le_bytes(bytes[offset..offset + 8].try_into().unwrap())
        };
        let l0 = load8(0) & MASK51;
        let l1 = (load8(6) >> 3) & MASK51;
        let l2 = (load8(12) >> 6) & MASK51;
        let l3 = (load8(19) >> 1) & MASK51;
        let l4 = (load8(24) >> 12) & MASK51;
        Self([l0, l1, l2, l3, l4])
    }

    fn to_bytes(self) -> [u8; 32] {
        let mut t = self.0;
        // Full carry propagation twice.
        for _ in 0..2 {
            t[1] += t[0] >> 51;
            t[0] &= MASK51;
            t[2] += t[1] >> 51;
            t[1] &= MASK51;
            t[3] += t[2] >> 51;
            t[2] &= MASK51;
            t[4] += t[3] >> 51;
            t[3] &= MASK51;
            t[0] += 19 * (t[4] >> 51);
            t[4] &= MASK51;
        }
        // Conditional subtraction of p = 2^255 - 19.
        let mut q = (t[0] + 19) >> 51;
        q = (t[1] + q) >> 51;
        q = (t[2] + q) >> 51;
        q = (t[3] + q) >> 51;
        q = (t[4] + q) >> 51;
        t[0] += 19 * q;
        t[1] += t[0] >> 51;
        t[0] &= MASK51;
        t[2] += t[1] >> 51;
        t[1] &= MASK51;
        t[3] += t[2] >> 51;
        t[2] &= MASK51;
        t[4] += t[3] >> 51;
        t[3] &= MASK51;
        t[4] &= MASK51;

        let mut out = [0u8; 32];
        let mut bits = [0u64; 4];
        bits[0] = t[0] | (t[1] << 51);
        bits[1] = (t[1] >> 13) | (t[2] << 38);
        bits[2] = (t[2] >> 26) | (t[3] << 25);
        bits[3] = (t[3] >> 39) | (t[4] << 12);
        for i in 0..4 {
            out[i * 8..i * 8 + 8].copy_from_slice(&bits[i].to_le_bytes());
        }
        out
    }

    fn add(self, rhs: Self) -> Self {
        Self([
            self.0[0] + rhs.0[0],
            self.0[1] + rhs.0[1],
            self.0[2] + rhs.0[2],
            self.0[3] + rhs.0[3],
            self.0[4] + rhs.0[4],
        ])
    }

    fn sub(self, rhs: Self) -> Self {
        // Add 4*p to prevent underflow (each limb < 2^53).
        const P0: u64 = 0x7ffffffffffed * 4;
        const PN: u64 = 0x7ffffffffffff * 4;
        let mut r = Self([
            (self.0[0] + P0) - rhs.0[0],
            (self.0[1] + PN) - rhs.0[1],
            (self.0[2] + PN) - rhs.0[2],
            (self.0[3] + PN) - rhs.0[3],
            (self.0[4] + PN) - rhs.0[4],
        ]);
        r.reduce_weak();
        r
    }

    fn reduce_weak(&mut self) {
        self.0[1] += self.0[0] >> 51;
        self.0[0] &= MASK51;
        self.0[2] += self.0[1] >> 51;
        self.0[1] &= MASK51;
        self.0[3] += self.0[2] >> 51;
        self.0[2] &= MASK51;
        self.0[4] += self.0[3] >> 51;
        self.0[3] &= MASK51;
        self.0[0] += 19 * (self.0[4] >> 51);
        self.0[4] &= MASK51;
    }

    fn mul(self, rhs: Self) -> Self {
        let a = self.0.map(u128::from);
        let b = rhs.0.map(u128::from);
        let b1_19 = b[1] * 19;
        let b2_19 = b[2] * 19;
        let b3_19 = b[3] * 19;
        let b4_19 = b[4] * 19;

        let mut c0 = a[0] * b[0] + a[1] * b4_19 + a[2] * b3_19 + a[3] * b2_19 + a[4] * b1_19;
        let mut c1 = a[0] * b[1] + a[1] * b[0] + a[2] * b4_19 + a[3] * b3_19 + a[4] * b2_19;
        let mut c2 = a[0] * b[2] + a[1] * b[1] + a[2] * b[0] + a[3] * b4_19 + a[4] * b3_19;
        let mut c3 = a[0] * b[3] + a[1] * b[2] + a[2] * b[1] + a[3] * b[0] + a[4] * b4_19;
        let mut c4 = a[0] * b[4] + a[1] * b[3] + a[2] * b[2] + a[3] * b[1] + a[4] * b[0];

        c1 += c0 >> 51;
        let r0 = (c0 as u64) & MASK51;
        c2 += c1 >> 51;
        let r1 = (c1 as u64) & MASK51;
        c3 += c2 >> 51;
        let r2 = (c2 as u64) & MASK51;
        c4 += c3 >> 51;
        let r3 = (c3 as u64) & MASK51;
        let carry = c4 >> 51;
        let r4 = (c4 as u64) & MASK51;
        c0 = u128::from(r0) + carry * 19;
        let r0 = (c0 as u64) & MASK51;
        let r1 = r1 + (c0 >> 51) as u64;
        Self([r0, r1, r2, r3, r4])
    }

    fn sq(self) -> Self {
        self.mul(self)
    }

    fn mul_a24(self) -> Self {
        // a24 = 121665
        let mut c0 = u128::from(self.0[0]) * 121665;
        let mut c1 = u128::from(self.0[1]) * 121665;
        let mut c2 = u128::from(self.0[2]) * 121665;
        let mut c3 = u128::from(self.0[3]) * 121665;
        let mut c4 = u128::from(self.0[4]) * 121665;
        c1 += c0 >> 51;
        let r0 = (c0 as u64) & MASK51;
        c2 += c1 >> 51;
        let r1 = (c1 as u64) & MASK51;
        c3 += c2 >> 51;
        let r2 = (c2 as u64) & MASK51;
        c4 += c3 >> 51;
        let r3 = (c3 as u64) & MASK51;
        let carry = c4 >> 51;
        let r4 = (c4 as u64) & MASK51;
        c0 = u128::from(r0) + carry * 19;
        let r0 = (c0 as u64) & MASK51;
        let r1 = r1 + (c0 >> 51) as u64;
        Self([r0, r1, r2, r3, r4])
    }

    fn inv(self) -> Self {
        // self^(p - 2) where p - 2 = 2^255 - 21.
        let z2 = self.sq();
        let z9 = z2.sq().sq().mul(self);
        let z11 = z9.mul(z2);
        let t0 = z11.sq().mul(z9);
        let mut t1 = t0;
        for _ in 0..5 {
            t1 = t1.sq();
        }
        let z_10_0 = t1.mul(t0);
        let mut t2 = z_10_0;
        for _ in 0..10 {
            t2 = t2.sq();
        }
        let z_20_0 = t2.mul(z_10_0);
        let mut t3 = z_20_0;
        for _ in 0..20 {
            t3 = t3.sq();
        }
        let z_40_0 = t3.mul(z_20_0);
        let mut t4 = z_40_0;
        for _ in 0..10 {
            t4 = t4.sq();
        }
        let z_50_0 = t4.mul(z_10_0);
        let mut t5 = z_50_0;
        for _ in 0..50 {
            t5 = t5.sq();
        }
        let z_100_0 = t5.mul(z_50_0);
        let mut t6 = z_100_0;
        for _ in 0..100 {
            t6 = t6.sq();
        }
        let z_200_0 = t6.mul(z_100_0);
        let mut t7 = z_200_0;
        for _ in 0..50 {
            t7 = t7.sq();
        }
        let z_250_0 = t7.mul(z_50_0);
        let mut t8 = z_250_0;
        for _ in 0..5 {
            t8 = t8.sq();
        }
        t8.mul(z11)
    }

    fn cswap(swap: u64, a: &mut Self, b: &mut Self) {
        let mask = 0u64.wrapping_sub(swap & 1);
        for i in 0..5 {
            let x = mask & (a.0[i] ^ b.0[i]);
            a.0[i] ^= x;
            b.0[i] ^= x;
        }
    }
}

/// RFC 7748 X25519 scalar multiplication `X25519(k, u)`.
pub fn x25519(scalar: [u8; 32], mut u_coord: [u8; 32]) -> [u8; 32] {
    let mut k = scalar;
    k[0] &= 248;
    k[31] &= 127;
    k[31] |= 64;
    u_coord[31] &= 127;

    let x_1 = Fe::from_bytes(&u_coord);
    let mut x_2 = Fe::ONE;
    let mut z_2 = Fe::ZERO;
    let mut x_3 = x_1;
    let mut z_3 = Fe::ONE;
    let mut swap = 0u64;

    for t in (0..255).rev() {
        let k_t = u64::from((k[t >> 3] >> (t & 7)) & 1);
        swap ^= k_t;
        Fe::cswap(swap, &mut x_2, &mut x_3);
        Fe::cswap(swap, &mut z_2, &mut z_3);
        swap = k_t;

        let a = x_2.add(z_2);
        let aa = a.sq();
        let b = x_2.sub(z_2);
        let bb = b.sq();
        let e = aa.sub(bb);
        let c = x_3.add(z_3);
        let d = x_3.sub(z_3);
        let da = d.mul(a);
        let cb = c.mul(b);
        x_3 = da.add(cb).sq();
        z_3 = x_1.mul(da.sub(cb).sq());
        x_2 = aa.mul(bb);
        z_2 = e.mul(aa.add(e.mul_a24()));
    }
    Fe::cswap(swap, &mut x_2, &mut x_3);
    Fe::cswap(swap, &mut z_2, &mut z_3);
    x_2.mul(z_2.inv()).to_bytes()
}

/// RFC 7748 X25519 public key derivation from a 32-byte private scalar (`u = 9`).
pub fn x25519_public_key(private_key: [u8; 32]) -> [u8; 32] {
    let mut basepoint = [0u8; 32];
    basepoint[0] = 9;
    x25519(private_key, basepoint)
}

// --- RFC 2104 HMAC-SHA256 & RFC 5869 HKDF-SHA256 ---

pub fn hmac_sha256(key: &[u8], data: &[u8]) -> [u8; 32] {
    use sha2::{Digest, Sha256};
    let mut k_block = [0u8; 64];
    if key.len() > 64 {
        let hashed = Sha256::digest(key);
        k_block[..32].copy_from_slice(&hashed);
    } else {
        k_block[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0x36u8; 64];
    let mut opad = [0x5cu8; 64];
    for i in 0..64 {
        ipad[i] ^= k_block[i];
        opad[i] ^= k_block[i];
    }
    let mut inner = Sha256::new();
    inner.update(ipad);
    inner.update(data);
    let inner_digest = inner.finalize();

    let mut outer = Sha256::new();
    outer.update(opad);
    outer.update(inner_digest);
    let out = outer.finalize();
    let mut res = [0u8; 32];
    res.copy_from_slice(&out);
    res
}

pub fn hkdf_sha256_extract(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
    if salt.is_empty() {
        hmac_sha256(&[0u8; 32], ikm)
    } else {
        hmac_sha256(salt, ikm)
    }
}

pub fn hkdf_sha256_expand(prk: &[u8; 32], info: &[u8], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    let mut prev: Vec<u8> = Vec::new();
    let mut counter = 1u8;
    while out.len() < len {
        let mut msg = Vec::with_capacity(prev.len() + info.len() + 1);
        msg.extend_from_slice(&prev);
        msg.extend_from_slice(info);
        msg.push(counter);
        let t = hmac_sha256(prk, &msg);
        let take = (len - out.len()).min(t.len());
        out.extend_from_slice(&t[..take]);
        prev = t.to_vec();
        counter = counter.wrapping_add(1);
    }
    out
}

/// Exact `java.util.Arrays.hashCode(byte[])` implementation.
fn java_arrays_hash_code(bytes: &[u8]) -> i32 {
    let mut h: i32 = 1;
    for &b in bytes {
        h = h.wrapping_mul(31).wrapping_add(i32::from(b as i8));
    }
    h
}

/// Exact `java.util.Random` LCG used to derive 26.4 directional AES-CFB8 IVs.
struct JavaRandom {
    seed: u64,
}

impl JavaRandom {
    const MULTIPLIER: u64 = 0x5DEECE66D;
    const ADDEND: u64 = 0xB;
    const MASK: u64 = (1u64 << 48) - 1;

    fn new(seed: i64) -> Self {
        Self {
            seed: ((seed as u64) ^ Self::MULTIPLIER) & Self::MASK,
        }
    }

    fn next_u32(&mut self) -> u32 {
        self.seed = (self.seed.wrapping_mul(Self::MULTIPLIER).wrapping_add(Self::ADDEND)) & Self::MASK;
        (self.seed >> 16) as u32
    }

    fn next_bytes(&mut self, buf: &mut [u8]) {
        let mut i = 0;
        while i < buf.len() {
            let mut rnd = self.next_u32();
            let mut n = (buf.len() - i).min(4);
            while n > 0 {
                buf[i] = (rnd & 0xff) as u8;
                rnd >>= 8;
                i += 1;
                n -= 1;
            }
        }
    }
}

/// Encode the first 25 bytes of `auth_digest` as a 40-char uppercase Base32Hex string.
fn encode_server_hash_base32hex(auth_digest: &[u8; 32]) -> String {
    let mut out = String::with_capacity(40);
    for chunk in auth_digest[..25].chunks_exact(5) {
        let group: u64 = (u64::from(chunk[0]) << 32)
            | (u64::from(chunk[1]) << 24)
            | (u64::from(chunk[2]) << 16)
            | (u64::from(chunk[3]) << 8)
            | u64::from(chunk[4]);
        for step in 0..8 {
            let shift = 35 - step * 5;
            let idx = ((group >> shift) & 31) as usize;
            out.push(BASE32_HEX[idx] as char);
        }
    }
    out
}

/// Derived directional session keys, IVs, HMAC signature, and Mojang server hash for Minecraft 26.4.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionKeys26_4 {
    pub client_public_key_der: Vec<u8>,
    pub signature: [u8; 32],
    pub server_hash: String,
    pub server_to_client_key: [u8; 16],
    pub server_to_client_iv: [u8; 16],
    pub client_to_server_key: [u8; 16],
    pub client_to_server_iv: [u8; 16],
}

impl SessionKeys26_4 {
    /// Perform a fresh random-key X25519 + HKDF-SHA256 key exchange for Minecraft 26.4 (protocol 778).
    pub fn exchange(request: &EncryptionRequest26_4, client_name: &str) -> Result<Self> {
        Self::exchange_with_protocol(request, client_name, PROTOCOL_VERSION_26_4)
    }

    /// Perform a fresh random-key X25519 + HKDF-SHA256 key exchange bound to the negotiated wire protocol
    /// version (e.g. 778 for 26.4, 779 for 26.4.1).
    pub fn exchange_with_protocol(
        request: &EncryptionRequest26_4,
        client_name: &str,
        protocol_version: i32,
    ) -> Result<Self> {
        let mut priv_key = [0u8; 32];
        crate::crypto::random_bytes(&mut priv_key)?;
        Self::derive(request, client_name, priv_key, protocol_version)
    }

    /// Deterministic derivation matching vanilla 26.4 `SessionKeyExchange` (server = Peer A, client = Peer B).
    pub fn derive(
        request: &EncryptionRequest26_4,
        client_name: &str,
        client_private_key: [u8; 32],
        protocol_version: i32,
    ) -> Result<Self> {
        let server_pub_raw = decode_x25519_spki(&request.public_key)?;
        let client_pub_raw = x25519_public_key(client_private_key);
        let client_public_key_der = encode_x25519_spki(&client_pub_raw);
        let shared_secret = x25519(client_private_key, server_pub_raw);
        if shared_secret.iter().all(|&b| b == 0) {
            return Err(Error::new("X25519 shared secret is all zeros (low-order point)"));
        }

        let mut hkdf_salt = Vec::with_capacity(32);
        hkdf_salt.extend_from_slice(&request.salt.to_be_bytes());
        for &v in &HKDF_SALT_SUFFIX_LONGS {
            hkdf_salt.extend_from_slice(&v.to_be_bytes());
        }
        let prk = hkdf_sha256_extract(&hkdf_salt, &shared_secret);

        let peers = format!("a={};b={client_name}", request.server_id);
        let conn_params = format!("{peers};protocol={protocol_version}");

        let s2c_vec = hkdf_sha256_expand(&prk, format!("a_to_b;{conn_params}").as_bytes(), 16);
        let c2s_vec = hkdf_sha256_expand(&prk, format!("b_to_a;{conn_params}").as_bytes(), 16);
        let auth_key_vec = hkdf_sha256_expand(&prk, format!("authenticate;{peers}").as_bytes(), 32);
        let verify_key_vec = hkdf_sha256_expand(&prk, format!("verify;{peers}").as_bytes(), 32);

        let mut server_to_client_key = [0u8; 16];
        server_to_client_key.copy_from_slice(&s2c_vec);
        let mut client_to_server_key = [0u8; 16];
        client_to_server_key.copy_from_slice(&c2s_vec);

        let mut sig_msg = Vec::with_capacity(
            4 + 1 + 8 + 1 + 1 + 1 + request.server_id.len() + 1 + request.public_key.len() + 1 + client_name.len() + 1 + client_public_key_der.len(),
        );
        sig_msg.extend_from_slice(&protocol_version.to_be_bytes());
        sig_msg.push(SEPARATOR);
        sig_msg.extend_from_slice(&request.salt.to_be_bytes());
        sig_msg.push(SEPARATOR);
        sig_msg.push(if request.should_authenticate { 1u8 } else { 2u8 });
        sig_msg.push(SEPARATOR);
        sig_msg.extend_from_slice(request.server_id.as_bytes());
        sig_msg.push(SEPARATOR);
        sig_msg.extend_from_slice(&request.public_key);
        sig_msg.push(SEPARATOR);
        sig_msg.extend_from_slice(client_name.as_bytes());
        sig_msg.push(SEPARATOR);
        sig_msg.extend_from_slice(&client_public_key_der);
        let signature = hmac_sha256(&verify_key_vec, &sig_msg);

        let mut auth_msg = Vec::with_capacity(request.public_key.len() + 1 + client_public_key_der.len());
        auth_msg.extend_from_slice(&request.public_key);
        auth_msg.push(SEPARATOR);
        auth_msg.extend_from_slice(&client_public_key_der);
        let auth_digest = hmac_sha256(&auth_key_vec, &auth_msg);
        let server_hash = encode_server_hash_base32hex(&auth_digest);

        let mut rng = JavaRandom::new(i64::from(java_arrays_hash_code(&signature)));
        let mut server_to_client_iv = [0u8; 16];
        let mut client_to_server_iv = [0u8; 16];
        rng.next_bytes(&mut server_to_client_iv);
        rng.next_bytes(&mut client_to_server_iv);

        Ok(Self {
            client_public_key_der,
            signature,
            server_hash,
            server_to_client_key,
            server_to_client_iv,
            client_to_server_key,
            client_to_server_iv,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn online_mode_deferred_encryption_and_compression() {
        let mut sm = LoginOptionsStateMachine::new();
        assert!(!sm.active_encryption);
        assert_eq!(sm.active_compression_threshold, None);

        let opts = ConnectionOptions {
            enable_encryption: true,
            compression_threshold: Some(256),
        };
        let encoded = ApplyOptions {
            options: opts.clone(),
        }
        .encode();
        let decoded = ApplyOptions::decode(&encoded).unwrap();
        assert_eq!(decoded.options, opts);

        sm.on_server_options(decoded.options).unwrap();
        assert!(sm.has_pending());
        assert!(!sm.active_encryption);
        assert_eq!(sm.active_compression_threshold, None);

        let ack = OptionsApplied.encode();
        assert!(OptionsApplied::decode(&ack).is_ok());
        sm.acknowledge_sent().unwrap();
        assert!(!sm.has_pending());
        assert!(sm.active_encryption);
        assert_eq!(sm.active_compression_threshold, Some(256));
    }

    #[test]
    fn offline_cracked_mode_compression_without_encryption() {
        let mut sm = LoginOptionsStateMachine::new();
        let profile = GameProfile {
            uuid: crate::crypto::offline_uuid("OfflinePlayer"),
            name: "OfflinePlayer".into(),
            properties: vec![],
        };
        let pkt = LoginFinished26_4 {
            profile,
            session: 42,
            options: Some(ConnectionOptions {
                enable_encryption: false,
                compression_threshold: Some(256),
            }),
        };
        let bytes = pkt.encode();
        let decoded = LoginFinished26_4::decode(&bytes).unwrap();
        assert_eq!(decoded, pkt);

        sm.on_server_options(decoded.options.unwrap()).unwrap();
        assert!(!sm.active_encryption);
        assert_eq!(sm.active_compression_threshold, None);

        sm.acknowledge_sent().unwrap();
        assert!(!sm.active_encryption);
        assert_eq!(sm.active_compression_threshold, Some(256));
    }

    #[test]
    fn intention_host_uri_at_syntax_and_srv_origin() {
        let parsed = IntentionHost26_4::parse_address("hub@play.example.com?mode=skyblock&flag")
            .unwrap()
            .with_srv_origin("mc.example.com", 25565);
        assert_eq!(parsed.host, "play.example.com");
        let wire = parsed.to_wire_string().unwrap();
        assert_eq!(
            wire,
            "play.example.com?_id=hub&mode=skyblock&flag&_o=mc.example.com%3A25565"
        );
        let packet = encode_intention_26_4(&parsed, 25566, crate::packets::handshake::LOGIN).unwrap();
        assert!(!packet.is_empty());
    }

    #[test]
    fn intention_host_enforces_1024_char_limit() {
        let ok = IntentionHost26_4 {
            host: "a".repeat(1024),
            properties: vec![],
        };
        assert!(ok.to_wire_string().is_ok());

        let too_long = IntentionHost26_4 {
            host: "a".repeat(1025),
            properties: vec![],
        };
        assert!(too_long.to_wire_string().is_err());
    }

    fn hex_decode(s: &str) -> Vec<u8> {
        (0..s.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
            .collect()
    }

    #[test]
    fn rfc7748_x25519_vectors() {
        // RFC 7748 Section 5.2 test vector 1
        let scalar: [u8; 32] = hex_decode("a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4")
            .try_into()
            .unwrap();
        let u: [u8; 32] = hex_decode("e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c")
            .try_into()
            .unwrap();
        let expected = hex_decode("c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552");
        assert_eq!(x25519(scalar, u).to_vec(), expected);

        // RFC 7748 Section 6.1 Diffie-Hellman Alice/Bob
        let a_priv: [u8; 32] = hex_decode("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a")
            .try_into()
            .unwrap();
        let a_pub_expected = hex_decode("8520f0098930a754748b7ddcb43ef75a0dbf3a0d26381af4eba4a98eaa9b4e6a");
        let b_priv: [u8; 32] = hex_decode("5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb")
            .try_into()
            .unwrap();
        let b_pub_expected = hex_decode("de9edb7d7b7dc1b4d35b61c2ece435373f8343c85b78674dadfc7e146f882b4f");
        let shared_expected = hex_decode("4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742");

        let a_pub = x25519_public_key(a_priv);
        let b_pub = x25519_public_key(b_priv);
        assert_eq!(a_pub.to_vec(), a_pub_expected);
        assert_eq!(b_pub.to_vec(), b_pub_expected);
        assert_eq!(x25519(a_priv, b_pub).to_vec(), shared_expected);
        assert_eq!(x25519(b_priv, a_pub).to_vec(), shared_expected);
    }

    #[test]
    fn rfc5869_hkdf_sha256_test_case_1() {
        let ikm = hex_decode("0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b");
        let salt = hex_decode("000102030405060708090a0b0c");
        let info = hex_decode("f0f1f2f3f4f5f6f7f8f9");
        let prk = hkdf_sha256_extract(&salt, &ikm);
        assert_eq!(
            prk.to_vec(),
            hex_decode("077709362c2e32df0ddc3f0dc47bba6390b6c73bb50f9c3122ec844ad7c2b3e5")
        );
        let okm = hkdf_sha256_expand(&prk, &info, 42);
        assert_eq!(
            okm,
            hex_decode("3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865")
        );
    }

    #[test]
    fn encryption_request_and_response_26_4_wire_round_trip() {
        let server_priv = [0x11u8; 32];
        let server_pub_der = encode_x25519_spki(&x25519_public_key(server_priv));
        let req = EncryptionRequest26_4 {
            salt: -1234567890123456789,
            server_id: "".to_string(),
            public_key: server_pub_der.clone(),
            should_authenticate: true,
        };
        let req_bytes = req.encode();
        assert_eq!(EncryptionRequest26_4::decode(&req_bytes).unwrap(), req);

        let client_priv = [0x22u8; 32];
        let keys = SessionKeys26_4::derive(&req, "Player264", client_priv, PROTOCOL_VERSION_26_4).unwrap();
        assert_eq!(keys.server_hash.len(), 40);
        assert!(keys.server_hash.bytes().all(|b| BASE32_HEX.contains(&b)));
        assert_ne!(keys.server_to_client_key, keys.client_to_server_key);
        assert_ne!(keys.server_to_client_iv, keys.client_to_server_iv);

        let resp = EncryptionResponse26_4 {
            public_key: keys.client_public_key_der.clone(),
            signature: keys.signature,
        };
        let resp_bytes = resp.encode();
        // 1-byte VarInt len (44) + 44-byte SPKI DER + 32-byte raw signature = 77 bytes exact
        assert_eq!(resp_bytes.len(), 1 + 44 + 32);
        assert_eq!(EncryptionResponse26_4::decode(&resp_bytes).unwrap(), resp);
    }

    #[test]
    fn session_keys_26_4_matches_java_session_key_exchange_golden_vector() {
        let server_priv: [u8; 32] = hex_decode("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a")
            .try_into()
            .unwrap();
        let client_priv: [u8; 32] = hex_decode("5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb")
            .try_into()
            .unwrap();
        let req = EncryptionRequest26_4 {
            salt: -1234567890123456789,
            server_id: "".to_string(),
            public_key: encode_x25519_spki(&x25519_public_key(server_priv)),
            should_authenticate: true,
        };
        let keys = SessionKeys26_4::derive(&req, "Player264", client_priv, PROTOCOL_VERSION_26_4).unwrap();
        assert_eq!(keys.server_to_client_key.to_vec(), hex_decode("1577680eae9901022aa3430afafd17b1"));
        assert_eq!(keys.client_to_server_key.to_vec(), hex_decode("4d8b5e5d7147a0cdca417ea58b936e68"));
        assert_eq!(keys.server_to_client_iv.to_vec(), hex_decode("4fa6c72caefa12190d32eb962b01696d"));
        assert_eq!(keys.client_to_server_iv.to_vec(), hex_decode("455fca0b6de4ecb1fea71f311cd52a59"));
        assert_eq!(keys.signature.to_vec(), hex_decode("e8b40f3f777e8f8e16413cd5924a2c41da4ad22cc017a63f02c6b95de5250c5b"));
        assert_eq!(keys.server_hash, "MIGQ9FMKA14E6K3QLLAT6HIKBKQQ9M8NDQQIL35U");
    }

    #[test]
    fn v26_4_1_protocol_779_changes_keys_and_signature() {
        let server_priv = [7u8; 32];
        let server_pub = encode_x25519_spki(&x25519_public_key(server_priv));
        let req = EncryptionRequest26_4 {
            server_id: String::new(),
            public_key: server_pub,
            salt: 0x0123_4567_89ab_cdef_u64 as i64,
            should_authenticate: true,
        };
        let client_priv = [9u8; 32];
        let k778 = SessionKeys26_4::derive(&req, "Tino", client_priv, 778).unwrap();
        let k779 = SessionKeys26_4::derive(&req, "Tino", client_priv, 779).unwrap();
        assert_ne!(k778.signature, k779.signature);
        assert_ne!(k778.server_to_client_key, k779.server_to_client_key);
        assert_ne!(k778.client_to_server_key, k779.client_to_server_key);
        assert_eq!(k778.server_hash, k779.server_hash);
    }
}
