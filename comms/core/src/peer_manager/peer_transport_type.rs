//  Copyright 2026. The Tari Project
//
//  Redistribution and use in source and binary forms, with or without modification, are permitted provided that the
//  following conditions are met:
//
//  1. Redistributions of source code must retain the above copyright notice, this list of conditions and the following
//  disclaimer.
//
//  2. Redistributions in binary form must reproduce the above copyright notice, this list of conditions and the
//  following disclaimer in the documentation and/or other materials provided with the distribution.
//
//  3. Neither the name of the copyright holder nor the names of its contributors may be used to endorse or promote
//  products derived from this software without specific prior written permission.
//
//  THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES,
//  INCLUDING, BUT NOT LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
//  DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
//  SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR
//  SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY,
//  WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE
//  USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

use serde::{Deserialize, Serialize};

use crate::types::TransportProtocol;

/// Peer transport selection mode. Controls which transport protocols are eligible when choosing
/// new peers and dial addresses, and the order of preference between them.
///
/// This is scoped to peer selection only - it does not change which underlying transport(s) the
/// node listens on or how individual connections are established.
#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields, rename_all = "snake_case")]
pub enum PeerTransportType {
    /// Tor only. Only onion addresses are considered when picking peers / dial addresses.
    Tor,
    /// TCP only. Only IPv4 / IPv6 addresses are considered.
    Tcp,
    /// Both Tor and TCP are enabled. Tor (onion) addresses are preferred over TCP.
    TorTcp,
    /// Both TCP and Tor are enabled. TCP (IPv4 / IPv6) addresses are preferred over Tor. Default.
    #[default]
    TcpTor,
}

impl PeerTransportType {
    /// Returns the transport protocols this mode considers, in preference order
    /// (most-preferred first). The same vec is used both to filter peers / addresses and to
    /// sort them by preference when dialing.
    pub fn supported_protocols(&self) -> Vec<TransportProtocol> {
        match self {
            PeerTransportType::Tor => vec![TransportProtocol::Onion],
            PeerTransportType::Tcp => vec![TransportProtocol::Ipv4, TransportProtocol::Ipv6],
            PeerTransportType::TorTcp => vec![
                TransportProtocol::Onion,
                TransportProtocol::Ipv4,
                TransportProtocol::Ipv6,
            ],
            PeerTransportType::TcpTor => vec![
                TransportProtocol::Ipv4,
                TransportProtocol::Ipv6,
                TransportProtocol::Onion,
            ],
        }
    }

    /// Returns true if this mode would consider `protocol` when picking a peer or dial address.
    pub fn allows(&self, protocol: TransportProtocol) -> bool {
        self.supported_protocols().contains(&protocol)
    }

    /// Returns the preference rank for `protocol` (0 = most preferred). Returns `None` if this
    /// mode does not consider the protocol at all.
    pub fn preference_rank(&self, protocol: TransportProtocol) -> Option<usize> {
        self.supported_protocols().iter().position(|p| *p == protocol)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn default_is_tcp_tor() {
        assert_eq!(PeerTransportType::default(), PeerTransportType::TcpTor);
    }

    #[test]
    fn tor_mode_only_allows_onion() {
        let t = PeerTransportType::Tor;
        assert_eq!(t.supported_protocols(), vec![TransportProtocol::Onion]);
        assert!(t.allows(TransportProtocol::Onion));
        assert!(!t.allows(TransportProtocol::Ipv4));
        assert!(!t.allows(TransportProtocol::Ipv6));
        assert!(!t.allows(TransportProtocol::Memory));
        assert_eq!(t.preference_rank(TransportProtocol::Onion), Some(0));
        assert_eq!(t.preference_rank(TransportProtocol::Ipv4), None);
    }

    #[test]
    fn tcp_mode_only_allows_ip() {
        let t = PeerTransportType::Tcp;
        assert_eq!(
            t.supported_protocols(),
            vec![TransportProtocol::Ipv4, TransportProtocol::Ipv6]
        );
        assert!(t.allows(TransportProtocol::Ipv4));
        assert!(t.allows(TransportProtocol::Ipv6));
        assert!(!t.allows(TransportProtocol::Onion));
        assert_eq!(t.preference_rank(TransportProtocol::Ipv4), Some(0));
        assert_eq!(t.preference_rank(TransportProtocol::Ipv6), Some(1));
        assert_eq!(t.preference_rank(TransportProtocol::Onion), None);
    }

    #[test]
    fn tor_tcp_mode_prefers_onion() {
        let t = PeerTransportType::TorTcp;
        let protocols = t.supported_protocols();
        assert_eq!(protocols.first(), Some(&TransportProtocol::Onion));
        assert!(t.allows(TransportProtocol::Onion));
        assert!(t.allows(TransportProtocol::Ipv4));
        assert!(t.allows(TransportProtocol::Ipv6));
        assert!(!t.allows(TransportProtocol::Memory));
        assert!(
            t.preference_rank(TransportProtocol::Onion).unwrap()
                < t.preference_rank(TransportProtocol::Ipv4).unwrap()
        );
        assert!(
            t.preference_rank(TransportProtocol::Onion).unwrap()
                < t.preference_rank(TransportProtocol::Ipv6).unwrap()
        );
    }

    #[test]
    fn tcp_tor_mode_prefers_tcp() {
        let t = PeerTransportType::TcpTor;
        let protocols = t.supported_protocols();
        assert_eq!(protocols.first(), Some(&TransportProtocol::Ipv4));
        assert!(t.allows(TransportProtocol::Ipv4));
        assert!(t.allows(TransportProtocol::Ipv6));
        assert!(t.allows(TransportProtocol::Onion));
        assert!(!t.allows(TransportProtocol::Memory));
        assert!(
            t.preference_rank(TransportProtocol::Ipv4).unwrap()
                < t.preference_rank(TransportProtocol::Onion).unwrap()
        );
        assert!(
            t.preference_rank(TransportProtocol::Ipv6).unwrap()
                < t.preference_rank(TransportProtocol::Onion).unwrap()
        );
    }
}
