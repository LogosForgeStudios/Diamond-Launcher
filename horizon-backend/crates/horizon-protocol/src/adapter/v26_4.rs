//! Packet ids of protocol 778 (26.4) against the pinned 777 (26.3).
//! Generated from both versions' Mojang --reports packets.json dumps;
//! do not edit by hand.
use crate::State;

pub const PROTOCOL: i32 = 778;
pub const NAME: &str = "26.4";

#[rustfmt::skip]
const HANDSHAKE_CLIENTBOUND: &[Option<u8>] = &[
];
#[rustfmt::skip]
const HANDSHAKE_SERVERBOUND: &[Option<u8>] = &[
    Some(0),
];
#[rustfmt::skip]
const STATUS_CLIENTBOUND: &[Option<u8>] = &[
    Some(0), Some(1),
];
#[rustfmt::skip]
const STATUS_SERVERBOUND: &[Option<u8>] = &[
    Some(0), Some(1),
];
#[rustfmt::skip]
const LOGIN_CLIENTBOUND: &[Option<u8>] = &[
    Some(0), Some(1), Some(2), Some(3), Some(4), Some(5), Some(6),
];
#[rustfmt::skip]
const LOGIN_SERVERBOUND: &[Option<u8>] = &[
    Some(0), Some(1), Some(2), Some(3), Some(4),
];
#[rustfmt::skip]
const CONFIGURATION_CLIENTBOUND: &[Option<u8>] = &[
    Some(0), Some(1), Some(2), Some(3), Some(4), Some(5), Some(6), Some(7), Some(8), Some(9), Some(10), Some(11),
    Some(12), Some(13), Some(14), Some(15), Some(16), Some(17), Some(18), Some(19), Some(20), None,
];
#[rustfmt::skip]
const CONFIGURATION_SERVERBOUND: &[Option<u8>] = &[
    Some(0), Some(1), Some(2), Some(3), Some(4), Some(5), Some(6), Some(7), Some(8), Some(9),
];
#[rustfmt::skip]
const PLAY_CLIENTBOUND: &[Option<u8>] = &[
    Some(0), Some(1), None, Some(2), Some(3), Some(4), Some(5), Some(6), Some(7), Some(8), Some(9), Some(10),
    Some(11), Some(12), Some(13), Some(14), Some(15), Some(16), Some(17), Some(18), Some(19), Some(20), Some(21), Some(22),
    Some(23), Some(24), Some(25), Some(26), Some(27), Some(28), Some(29), Some(30), Some(31), Some(32), Some(33), Some(34),
    Some(35), Some(36), Some(37), Some(38), Some(39), Some(40), Some(41), Some(42), Some(43), Some(44), Some(45), Some(46),
    Some(47), Some(48), Some(49), Some(50), Some(51), Some(52), Some(53), Some(54), Some(55), Some(56), Some(57), Some(58),
    Some(59), Some(60), Some(61), Some(62), Some(63), Some(64), Some(65), Some(66), Some(67), Some(68), Some(69), Some(70),
    Some(71), Some(72), Some(73), Some(74), Some(75), Some(76), Some(77), Some(78), Some(79), Some(80), Some(81), Some(82),
    Some(83), Some(84), Some(85), Some(86), Some(87), Some(88), Some(89), Some(90), Some(91), Some(92), Some(93), Some(94),
    Some(95), Some(96), Some(97), Some(98), Some(99), Some(100), Some(101), Some(102), Some(103), Some(104), Some(105), Some(106),
    Some(107), Some(108), Some(109), Some(110), Some(111), Some(112), Some(113), Some(114), Some(115), Some(116), Some(117), Some(118),
    Some(119), Some(120), Some(121), Some(122), Some(123), Some(124), Some(125), Some(126), Some(127), Some(128), Some(129), Some(130),
    Some(131), Some(132), Some(133), Some(134), Some(135), Some(136), Some(137), Some(138), Some(139), Some(140), Some(141), Some(142),
    Some(143),
];
#[rustfmt::skip]
const PLAY_SERVERBOUND: &[Option<u8>] = &[
    Some(0), Some(1), Some(2), Some(3), Some(4), Some(5), Some(6), Some(7), Some(8), Some(9), Some(10), Some(11),
    Some(12), Some(13), Some(14), Some(15), Some(16), Some(17), Some(18), Some(19), Some(20), Some(21), Some(22), Some(23),
    Some(24), Some(25), Some(26), Some(27), Some(28), Some(29), Some(30), Some(31), Some(32), Some(33), Some(34), Some(35),
    Some(36), Some(37), Some(38), Some(39), Some(40), Some(41), Some(42), Some(43), Some(44), Some(45), Some(46), Some(47),
    Some(48), Some(49), Some(50), Some(51), Some(52), Some(53), Some(54), Some(55), Some(56), Some(57), Some(58), Some(59),
    Some(60), Some(61), Some(62), Some(63), Some(64), Some(65), Some(66), Some(67), Some(68),
];
/// For each id a 26.4 server sends in `state`, the pinned version's id of that packet.
pub fn clientbound(state: State) -> &'static [Option<u8>] {
    match state {
        State::Handshake => HANDSHAKE_CLIENTBOUND,
        State::Status => STATUS_CLIENTBOUND,
        State::Login => LOGIN_CLIENTBOUND,
        State::Configuration => CONFIGURATION_CLIENTBOUND,
        State::Play => PLAY_CLIENTBOUND,
    }
}
/// For each pinned-version id Horizon sends in `state`, the id a 26.4 server knows it by.
pub fn serverbound(state: State) -> &'static [Option<u8>] {
    match state {
        State::Handshake => HANDSHAKE_SERVERBOUND,
        State::Status => STATUS_SERVERBOUND,
        State::Login => LOGIN_SERVERBOUND,
        State::Configuration => CONFIGURATION_SERVERBOUND,
        State::Play => PLAY_SERVERBOUND,
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        State,
        adapter::{ServerVersion, session::Session, translate},
        buf::{Codec, Reader, Writer},
        ids::play::clientbound as cb,
        packets::play,
    };

    #[test]
    fn open_screen_remaps_26_4_menu_ids_to_pinned() {
        let session = Session::new(ServerVersion::V26_4);
        // 0..=7 unchanged (chests, dispenser, crafter); 9..=25 shifted down by 1 (anvil..stonecutter);
        // 8 is 26.4-only and maps to -1 so the client closes it gracefully instead of misrouting.
        let cases: &[(i32, i32)] = &[
            (0, 0),   // generic_9x1
            (5, 5),   // generic_9x6 (large chest)
            (7, 7),   // crafter_3x3
            (8, -1),  // 26.4-only menu (unmapped in pinned 26.3)
            (9, 8),   // anvil
            (10, 9),  // beacon
            (11, 10), // blast_furnace
            (12, 11), // brewing_stand
            (13, 12), // crafting
            (14, 13), // enchantment
            (15, 14), // furnace
            (25, 24), // stonecutter
        ];
        for &(wire_menu, expected_pinned) in cases {
            let mut w = Writer::new();
            play::OpenScreen::write(
                &play::OpenScreen {
                    container: 3,
                    menu: wire_menu,
                    title: horizon_world::nbt::Tag::String("Test".into()),
                },
                &mut w,
            );
            let (out_id, out_body) =
                translate::clientbound(&session, State::Play, cb::OPEN_SCREEN, &w.data)
                    .unwrap()
                    .unwrap();
            assert_eq!(out_id, cb::OPEN_SCREEN);
            let body = out_body.expect("OpenScreen must be remapped for 26.4");
            let decoded = play::OpenScreen::read(&mut Reader::new(&body)).unwrap();
            assert_eq!(decoded.container, 3);
            assert_eq!(
                decoded.menu, expected_pinned,
                "26.4 menu id {wire_menu} should map to pinned {expected_pinned}"
            );
        }
    }
}
