use std::fmt;

use horizon_version::GameVersion;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConnectionPhase {
    Handshaking,
    Login,
    VirtualConfiguration,
    Play,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryEntry {
    pub id: String,
    pub properties: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagGroup {
    pub registry: String,
    pub tags: Vec<(String, Vec<String>)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VirtualConfigEvent {
    RegistryData {
        registry_id: String,
        entries: Vec<RegistryEntry>,
    },
    UpdateTags {
        groups: Vec<TagGroup>,
    },
    FinishConfiguration,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VirtualConfigError {
    VersionUsesNativeConfiguration(GameVersion),
    InvalidTransition {
        from: ConnectionPhase,
        event: &'static str,
    },
}

impl fmt::Display for VirtualConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VersionUsesNativeConfiguration(v) => {
                write!(f, "version {} uses native configuration state", v)
            }
            Self::InvalidTransition { from, event } => {
                write!(f, "invalid transition from {:?} on {}", from, event)
            }
        }
    }
}

impl std::error::Error for VirtualConfigError {}

#[derive(Debug, Clone)]
pub struct VirtualConfigMachine {
    version: GameVersion,
    phase: ConnectionPhase,
    player_uuid: Option<String>,
    player_name: Option<String>,
    buffered_play_packets: Vec<Vec<u8>>,
}

impl VirtualConfigMachine {
    pub fn new(version: GameVersion) -> Self {
        Self {
            version,
            phase: ConnectionPhase::Handshaking,
            player_uuid: None,
            player_name: None,
            buffered_play_packets: Vec::new(),
        }
    }

    pub fn version(&self) -> GameVersion {
        self.version
    }

    pub fn phase(&self) -> ConnectionPhase {
        self.phase
    }

    pub fn player_uuid(&self) -> Option<&str> {
        self.player_uuid.as_deref()
    }

    pub fn player_name(&self) -> Option<&str> {
        self.player_name.as_deref()
    }

    pub fn requires_virtual_config(&self) -> bool {
        self.version.profile().requires_virtual_configuration()
    }

    pub fn begin_login(&mut self) -> Result<(), VirtualConfigError> {
        if self.phase != ConnectionPhase::Handshaking {
            return Err(VirtualConfigError::InvalidTransition {
                from: self.phase,
                event: "begin_login",
            });
        }
        self.phase = ConnectionPhase::Login;
        Ok(())
    }

    pub fn on_login_success(
        &mut self,
        uuid: impl Into<String>,
        username: impl Into<String>,
    ) -> Result<Vec<VirtualConfigEvent>, VirtualConfigError> {
        if !self.requires_virtual_config() {
            return Err(VirtualConfigError::VersionUsesNativeConfiguration(
                self.version,
            ));
        }
        if self.phase != ConnectionPhase::Login {
            return Err(VirtualConfigError::InvalidTransition {
                from: self.phase,
                event: "on_login_success",
            });
        }

        self.player_uuid = Some(uuid.into());
        self.player_name = Some(username.into());
        self.phase = ConnectionPhase::VirtualConfiguration;

        let profile = self.version.profile();
        let min_y = profile.overworld_min_y.to_string();
        let height = profile.overworld_height.to_string();

        let dimension_registry = VirtualConfigEvent::RegistryData {
            registry_id: "minecraft:dimension_type".to_string(),
            entries: vec![
                RegistryEntry {
                    id: "minecraft:overworld".to_string(),
                    properties: vec![
                        ("min_y".to_string(), min_y),
                        ("height".to_string(), height),
                        ("has_skylight".to_string(), "true".to_string()),
                    ],
                },
                RegistryEntry {
                    id: "minecraft:the_nether".to_string(),
                    properties: vec![
                        ("min_y".to_string(), "0".to_string()),
                        ("height".to_string(), "256".to_string()),
                        ("has_skylight".to_string(), "false".to_string()),
                    ],
                },
                RegistryEntry {
                    id: "minecraft:the_end".to_string(),
                    properties: vec![
                        ("min_y".to_string(), "0".to_string()),
                        ("height".to_string(), "256".to_string()),
                        ("has_skylight".to_string(), "false".to_string()),
                    ],
                },
            ],
        };

        let biome_registry = VirtualConfigEvent::RegistryData {
            registry_id: "minecraft:worldgen/biome".to_string(),
            entries: vec![
                RegistryEntry {
                    id: "minecraft:plains".to_string(),
                    properties: vec![("temperature".to_string(), "0.8".to_string())],
                },
                RegistryEntry {
                    id: "minecraft:desert".to_string(),
                    properties: vec![("temperature".to_string(), "2.0".to_string())],
                },
                RegistryEntry {
                    id: "minecraft:forest".to_string(),
                    properties: vec![("temperature".to_string(), "0.7".to_string())],
                },
                RegistryEntry {
                    id: "minecraft:ocean".to_string(),
                    properties: vec![("temperature".to_string(), "0.5".to_string())],
                },
            ],
        };

        let tags_event = VirtualConfigEvent::UpdateTags {
            groups: vec![
                TagGroup {
                    registry: "minecraft:block".to_string(),
                    tags: vec![
                        (
                            "minecraft:planks".to_string(),
                            vec![
                                "minecraft:oak_planks".to_string(),
                                "minecraft:spruce_planks".to_string(),
                                "minecraft:birch_planks".to_string(),
                                "minecraft:jungle_planks".to_string(),
                                "minecraft:acacia_planks".to_string(),
                                "minecraft:dark_oak_planks".to_string(),
                            ],
                        ),
                        (
                            "minecraft:fences".to_string(),
                            vec![
                                "minecraft:oak_fence".to_string(),
                                "minecraft:spruce_fence".to_string(),
                                "minecraft:birch_fence".to_string(),
                                "minecraft:jungle_fence".to_string(),
                                "minecraft:acacia_fence".to_string(),
                                "minecraft:dark_oak_fence".to_string(),
                                "minecraft:nether_brick_fence".to_string(),
                            ],
                        ),
                    ],
                },
                TagGroup {
                    registry: "minecraft:fluid".to_string(),
                    tags: vec![
                        (
                            "minecraft:water".to_string(),
                            vec!["minecraft:water".to_string()],
                        ),
                        (
                            "minecraft:lava".to_string(),
                            vec!["minecraft:lava".to_string()],
                        ),
                    ],
                },
            ],
        };

        Ok(vec![
            dimension_registry,
            biome_registry,
            tags_event,
            VirtualConfigEvent::FinishConfiguration,
        ])
    }

    pub fn buffer_early_play_packet(&mut self, packet: Vec<u8>) -> Result<(), VirtualConfigError> {
        if self.phase != ConnectionPhase::VirtualConfiguration {
            return Err(VirtualConfigError::InvalidTransition {
                from: self.phase,
                event: "buffer_early_play_packet",
            });
        }
        self.buffered_play_packets.push(packet);
        Ok(())
    }

    pub fn acknowledge_finish_configuration(
        &mut self,
    ) -> Result<Vec<Vec<u8>>, VirtualConfigError> {
        if self.phase != ConnectionPhase::VirtualConfiguration {
            return Err(VirtualConfigError::InvalidTransition {
                from: self.phase,
                event: "acknowledge_finish_configuration",
            });
        }
        self.phase = ConnectionPhase::Play;
        Ok(std::mem::take(&mut self.buffered_play_packets))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_v1_8_9_virtual_configuration_lifecycle() {
        let mut machine = VirtualConfigMachine::new(GameVersion::V1_8_9);
        assert_eq!(machine.phase(), ConnectionPhase::Handshaking);
        assert!(machine.requires_virtual_config());

        machine.begin_login().unwrap();
        assert_eq!(machine.phase(), ConnectionPhase::Login);

        let events = machine
            .on_login_success("069a79f4-44e9-4726-a5be-fca90e38aaf5", "Notch")
            .unwrap();
        assert_eq!(machine.phase(), ConnectionPhase::VirtualConfiguration);
        assert_eq!(machine.player_name(), Some("Notch"));
        assert_eq!(
            machine.player_uuid(),
            Some("069a79f4-44e9-4726-a5be-fca90e38aaf5")
        );

        assert_eq!(events.len(), 4);
        assert!(matches!(
            &events[0],
            VirtualConfigEvent::RegistryData { registry_id, entries }
            if registry_id == "minecraft:dimension_type"
                && entries[0].properties.contains(&("min_y".to_string(), "0".to_string()))
                && entries[0].properties.contains(&("height".to_string(), "256".to_string()))
        ));
        assert!(matches!(
            &events[1],
            VirtualConfigEvent::RegistryData { registry_id, .. }
            if registry_id == "minecraft:worldgen/biome"
        ));
        assert!(matches!(&events[2], VirtualConfigEvent::UpdateTags { groups } if groups.len() == 2));
        assert_eq!(events[3], VirtualConfigEvent::FinishConfiguration);

        machine.buffer_early_play_packet(vec![0x01, 0x02]).unwrap();
        machine.buffer_early_play_packet(vec![0x21, 0xFF]).unwrap();

        let drained = machine.acknowledge_finish_configuration().unwrap();
        assert_eq!(machine.phase(), ConnectionPhase::Play);
        assert_eq!(drained, vec![vec![0x01, 0x02], vec![0x21, 0xFF]]);
    }

    #[test]
    fn v1_20_1_uses_extended_overworld_height_in_virtual_config() {
        let mut machine = VirtualConfigMachine::new(GameVersion::V1_20_1);
        machine.begin_login().unwrap();
        let events = machine.on_login_success("uuid-1", "Steve").unwrap();
        assert!(matches!(
            &events[0],
            VirtualConfigEvent::RegistryData { entries, .. }
            if entries[0].properties.contains(&("min_y".to_string(), "-64".to_string()))
                && entries[0].properties.contains(&("height".to_string(), "384".to_string()))
        ));
    }

    #[test]
    fn native_configuration_versions_are_rejected() {
        for version in [GameVersion::V1_21_4, GameVersion::V26_3] {
            let mut machine = VirtualConfigMachine::new(version);
            assert!(!machine.requires_virtual_config());
            machine.begin_login().unwrap();
            let err = machine.on_login_success("uuid", "Alex").unwrap_err();
            assert_eq!(
                err,
                VirtualConfigError::VersionUsesNativeConfiguration(version)
            );
        }
    }

    #[test]
    fn out_of_order_transitions_return_error() {
        let mut machine = VirtualConfigMachine::new(GameVersion::V1_8_9);
        assert!(machine.on_login_success("u", "n").is_err());
        assert!(machine.acknowledge_finish_configuration().is_err());
        assert!(machine.buffer_early_play_packet(vec![0x00]).is_err());
    }
}
