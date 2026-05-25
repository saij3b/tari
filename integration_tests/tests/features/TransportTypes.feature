# Copyright 2026 The Tari Project
# SPDX-License-Identifier: BSD-3-Clause

Feature: Peer Transport Types

    Scenario: Default peer transport mode is TcpTor
        Then the default peer transport mode is TcpTor

    Scenario: Tor mode enables Tor only
        Given peer transport mode is Tor
        Then protocol Onion is allowed
        Then protocol Ipv4 is not allowed
        Then protocol Ipv6 is not allowed
        Then the most preferred protocol is Onion

    Scenario: Tcp mode enables TCP only
        Given peer transport mode is Tcp
        Then protocol Ipv4 is allowed
        Then protocol Ipv6 is allowed
        Then protocol Onion is not allowed
        Then the most preferred protocol is Ipv4

    Scenario: TorTcp mode enables both and prefers Tor
        Given peer transport mode is TorTcp
        Then protocol Onion is allowed
        Then protocol Ipv4 is allowed
        Then protocol Ipv6 is allowed
        Then protocol Onion is preferred over Ipv4
        Then protocol Onion is preferred over Ipv6
        Then the most preferred protocol is Onion

    Scenario: TcpTor mode enables both and prefers TCP
        Given peer transport mode is TcpTor
        Then protocol Ipv4 is allowed
        Then protocol Ipv6 is allowed
        Then protocol Onion is allowed
        Then protocol Ipv4 is preferred over Onion
        Then protocol Ipv6 is preferred over Onion
        Then the most preferred protocol is Ipv4
