//   Copyright 2026. The Tari Project
//   SPDX-License-Identifier: BSD-3-Clause

use cucumber::{given, then};
use tari_comms::{peer_manager::PeerTransportType, types::TransportProtocol};
use tari_integration_tests::TariWorld;

fn parse_mode(name: &str) -> PeerTransportType {
    match name {
        "Tor" => PeerTransportType::Tor,
        "Tcp" => PeerTransportType::Tcp,
        "TorTcp" => PeerTransportType::TorTcp,
        "TcpTor" => PeerTransportType::TcpTor,
        other => panic!("Unknown peer transport mode '{other}'"),
    }
}

fn parse_protocol(name: &str) -> TransportProtocol {
    match name {
        "Ipv4" => TransportProtocol::Ipv4,
        "Ipv6" => TransportProtocol::Ipv6,
        "Onion" => TransportProtocol::Onion,
        "Memory" => TransportProtocol::Memory,
        other => panic!("Unknown transport protocol '{other}'"),
    }
}

#[given(expr = "peer transport mode is {word}")]
fn set_mode(world: &mut TariWorld, mode: String) {
    world.peer_transport_mode = Some(parse_mode(&mode));
}

#[then(expr = "the default peer transport mode is TcpTor")]
fn default_is_tcp_tor(_world: &mut TariWorld) {
    assert_eq!(PeerTransportType::default(), PeerTransportType::TcpTor);
}

#[then(expr = "protocol {word} is allowed")]
fn protocol_is_allowed(world: &mut TariWorld, protocol: String) {
    let mode = world
        .peer_transport_mode
        .expect("Set the peer transport mode first");
    assert!(
        mode.allows(parse_protocol(&protocol)),
        "{mode:?} should allow {protocol}"
    );
}

#[then(expr = "protocol {word} is not allowed")]
fn protocol_is_not_allowed(world: &mut TariWorld, protocol: String) {
    let mode = world
        .peer_transport_mode
        .expect("Set the peer transport mode first");
    assert!(
        !mode.allows(parse_protocol(&protocol)),
        "{mode:?} should not allow {protocol}"
    );
}

#[then(expr = "protocol {word} is preferred over {word}")]
fn protocol_preferred_over(world: &mut TariWorld, preferred: String, other: String) {
    let mode = world
        .peer_transport_mode
        .expect("Set the peer transport mode first");
    let p = mode
        .preference_rank(parse_protocol(&preferred))
        .unwrap_or_else(|| panic!("{mode:?} does not allow {preferred}"));
    let o = mode
        .preference_rank(parse_protocol(&other))
        .unwrap_or_else(|| panic!("{mode:?} does not allow {other}"));
    assert!(
        p < o,
        "{mode:?}: expected {preferred} (rank {p}) to be preferred over {other} (rank {o})"
    );
}

#[then(expr = "the most preferred protocol is {word}")]
fn most_preferred_is(world: &mut TariWorld, protocol: String) {
    let mode = world
        .peer_transport_mode
        .expect("Set the peer transport mode first");
    let first = mode
        .supported_protocols()
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("{mode:?} has no preferred protocol"));
    assert_eq!(first, parse_protocol(&protocol));
}
