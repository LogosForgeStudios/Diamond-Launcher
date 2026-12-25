use crate::codec::ProtoError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionState {
    Handshaking,
    Status,
    Login,
    Configuration,
    Play,
}

impl ConnectionState {
    pub fn transition(self, next: Self) -> Result<Self, ProtoError> {
        let valid = matches!(
            (self, next),
            (Self::Handshaking, Self::Status | Self::Login)
                | (Self::Login, Self::Configuration)
                | (Self::Configuration, Self::Play)
                | (Self::Play, Self::Configuration)
        );
        if valid {
            Ok(next)
        } else {
            Err(ProtoError::InvalidTransition)
        }
    }
}
