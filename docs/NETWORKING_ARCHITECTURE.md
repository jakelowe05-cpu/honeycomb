# Honeycomb networking architecture decision

Status: accepted direction; implementation is staged and not yet complete.
Date: 2026-12-05

## Goal

Make a trusted friend connection work across ordinary home networks and mobile networks without asking either person to discover public IP addresses or configure router port forwarding.

## Selected foundation: rust-libp2p

Use the maintained Rust implementation of libp2p as Honeycomb's networking transport. Do not embed a general-purpose web browser. A browser does not itself solve NAT traversal, peer discovery, or relay fallback.

The initial transport profile should use:
- QUIC where available, with TCP as a compatible fallback.
- Noise-authenticated, encrypted libp2p connections.
- Identify for exchanging peer capabilities and observed addresses.
- AutoNAT to determine whether a device is publicly reachable.
- Circuit Relay v2 for an inbound path when direct connectivity is unavailable.
- DCUtR (Direct Connection Upgrade through Relay) to attempt a direct hole-punched connection after rendezvous through a relay.
- Kademlia/rendezvous discovery for finding peers and relay providers, with invitation-based peer identity verification.

The libp2p hole-punching design uses a relay for coordination and keeps a relayed path available if a direct upgrade cannot be made. A public relay/bootstrap peer is still needed for first contact; it can be community-operated or self-hosted. Do not promise that a decentralized network has zero infrastructure.

## Security boundary: Honeycomb owns the data

The networking library is transport, routing, and reachability—not the authority for backup access.

1. Keep Honeycomb's existing device identity and trusted-device list as the application authorization source.
2. Bind the libp2p PeerId to the already-paired Honeycomb device identity during an explicit, user-approved pairing handshake. Never silently trust a newly discovered peer.
3. Keep backup content encrypted by Honeycomb before it enters the network. The relay must only forward opaque encrypted bytes.
4. Keep the existing application-level file authentication, hashes, safe-path checks, restore validation, and per-device permissions. Transport encryption is an additional layer, not a replacement.
5. A relay must not receive vault passphrases, content keys, plaintext file contents, or the ability to approve a backup.
6. Add explicit device revocation and pairing expiry before general release. Treat metadata such as peer identifiers, timing, and traffic volume as potentially visible to relays.
7. Do not claim independent security auditing. Fuzz and test protocol boundaries before using irreplaceable data.

## App experience

The user flow should become:
1. Tap **Add a person** and create a short-lived invitation (QR code and copyable text).
2. The other person scans/pastes it and sees the identity/fingerprint they are approving.
3. Both users approve. Honeycomb discovers a route automatically.
4. Status reads **Connecting directly**, **Using secure relay**, or **Offline**. No IP-address or port-forwarding field is exposed in the normal flow.
5. Backup transfer uses the same authenticated peer connection and the existing encrypted repository format.

Invitation codes are only for mutual consent and bootstrapping; they are not permanent account passwords or vault keys.

## Relay deployment model

Ship a small, separately runnable relay/bootstrap service with a documented Docker deployment and resource limits. Support multiple independently operated relay nodes and user-supplied relay addresses. The desktop/mobile apps should not depend on one hard-coded Honeycomb company server.

For the first cross-network test, operate one temporary public relay endpoint as a test fixture, clearly disclose that it is infrastructure, and make it replaceable. A relay is a bandwidth-forwarding fallback, not storage.

## Implementation sequence

1. Add libp2p behind a separate networking module and build a minimal node with persistent identity.
2. Add relay reservation, AutoNAT, Identify, DCUtR, and reconnect/backoff; verify direct and relayed paths.
3. Bind libp2p PeerIds to Honeycomb's existing Ed25519 device identity and pairing approval. Add revocation and expiring invitations.
4. Move pairing and backup-transfer streams onto the authenticated libp2p connection; remove direct-TCP-only address entry from the normal UI.
5. Run a two-network acceptance test: two residential networks, then residential-to-mobile hotspot, then forced-relay fallback. Transfer a generated encrypted test repository, verify hashes, interrupt/reconnect, and restore.
6. Port the same protocol/core to Android and test foreground/background lifecycle and battery/network changes. Do not present Android peer backup as working before those tests pass.

## Acceptance criteria

- No manual router configuration for the normal supported case.
- Direct connection is attempted when possible; relay fallback works when hole punching fails.
- Pairing is mutual, explicit, expiring, and tied to the expected Honeycomb identity.
- Relay cannot decrypt backup content or authorize transfers.
- Transfer integrity and restore checks pass after interrupted and resumed sessions.
- The relay endpoint is configurable and self-hostable.
- Windows and Android use interoperable protocol messages and compatible identity/authorization rules.

## Current state and limitation

The existing preview still uses direct TCP sockets in `src/pairing.rs` and `src/peer.rs`. This decision document does not change that behavior. Until steps 1–5 are implemented and tested, cross-location pairing may still fail behind NAT/CGNAT. Do not use the current preview as the only copy of important data.
