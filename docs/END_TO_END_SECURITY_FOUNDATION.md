# Honeycomb End-to-End Security Foundation

Status: design and implementation gate; not a security certification.

This document defines the security boundary for peer backup and the work required before it can be described as production-ready end-to-end encrypted (E2EE).

## Security promise

A peer that stores a backup receives ciphertext only. It must not receive the owner's file contents, decryption keys, recovery secret, or plaintext file names and directory structure. Honeycomb's servers (if any are introduced) must not hold user decryption keys. The owner controls which peers are trusted, what each peer may store, and when that trust is revoked.

E2EE does not protect data while it is unlocked on a compromised endpoint. A friend who controls a device may delete, withhold, replay, or corrupt ciphertext and observe storage size and transfer timing. The design must state these limits plainly.

## Existing implementation inventory

- `src/vault.rs`: Argon2id derives a key from a passphrase; XChaCha20-Poly1305 encrypts each file with a random salt and nonce. The current file container has an authenticated ciphertext body.
- `src/identity.rs`: Ed25519 device signing identity is stored encrypted by the vault; public identity metadata is stored separately.
- `src/pairing.rs`: Noise `NNpsk0_25519_ChaChaPoly_BLAKE2s` establishes an encrypted pairing channel using a user-entered pairing code, then exchanges signed device identities.
- `src/peer.rs`: transfers an already-encrypted `.hny` container over TCP. It checks the container header and size, but the transfer protocol does not authenticate the remote peer or bind the transfer to a paired identity.
- `src/backup.rs`: encrypts the snapshot manifest with the passphrase. The manifest includes relative paths and hashes, but remains encrypted at rest in the backup repository.

These components are a useful foundation, not proof of a complete E2EE system.

## Required architecture

### 1. Separate identity, encryption, and recovery keys

- Keep device signing keys (Ed25519) distinct from file-encryption keys.
- Use ephemeral or per-device X25519 key agreement only through a reviewed protocol/library; never derive an encryption key by reusing an Ed25519 private key.
- Generate random data-encryption keys (DEKs) for backup objects. Encrypt each object locally before it enters the peer-transfer layer.
- Wrap DEKs for the owner's authorized devices using a versioned key-encryption-key (KEK) hierarchy. A storage peer never receives a wrapping key.
- Protect recovery material with a user-held recovery secret and a documented recovery process. Do not silently escrow keys with Honeycomb.

### 2. Authenticated peer sessions

- A successful pairing must pin the peer's public identity key and show a human-verifiable identity fingerprint.
- Every later transfer must establish an authenticated, encrypted session bound to both pinned identities, using a reviewed Noise pattern or equivalent authenticated protocol.
- Bind protocol version, peer identities, transfer ID, object ID, and authorization context into authenticated transcript data.
- Reject unknown, changed, expired, or revoked peer identities. Do not fall back to unauthenticated TCP.
- Pairing codes must be short-lived, single-use, rate-limited, and generated with a cryptographically secure random generator. A code must not become a permanent shared secret.

### 3. Encrypted backup objects

- Encrypt locally before transfer. A peer stores opaque, independently authenticated objects.
- Keep file names, relative paths, directory structure, and manifest contents inside encrypted metadata.
- Use unique nonces with each key; never reuse a nonce for the same AEAD key.
- Include format version and object identifiers as authenticated associated data.
- Verify authentication and content integrity before accepting a restored file. A hash supplied only by an untrusted storage peer is not sufficient proof.
- Design chunking and streaming for large files without loading the entire file into memory.

### 4. Authorization, quotas, and revocation

- A peer agreement is explicit and mutual: owner identity, allowed encrypted storage quota, expiry/renewal, and whether any separate file-sharing permission exists.
- Backup-storage permission never grants permission to decrypt, browse, or share the owner's files.
- Enforce quotas on the receiving device and report actual reserved/used space.
- Revocation prevents future authenticated sessions and future key grants. It cannot erase ciphertext already copied by a malicious peer.
- For revocation of access to future data, rotate the relevant object keys or key-wrapping grants. Do not promise retroactive recall of old ciphertext.

### 5. Availability and recovery

- Treat peers as untrusted for availability: they may go offline, withhold data, or delete it.
- Keep authenticated object manifests and integrity checks so restores can detect missing, stale, or altered data.
- Test restore on a clean device using only the user's recovery material and authorized peer copies.
- Clearly warn that losing all authorized devices and recovery material means the encrypted data may be permanently unrecoverable.

## Immediate code gaps to close

1. Replace the current unauthenticated TCP file-transfer protocol with a session authenticated against the pinned peer identity and an explicit storage agreement.
2. Bind each transfer to a fresh transfer ID, object ID, direction, expected length, and authorization decision; reject replay and oversized frames.
3. Stop using one user passphrase directly as the long-lived encryption key for every backup object. Introduce random per-object DEKs and versioned key wrapping, preserving a migration path for existing `.hny` backups.
4. Ensure secret buffers are zeroized where practical and never log secrets, pairing codes, plaintext paths, or key material.
5. Add negative tests: wrong peer key, changed peer key, expired/reused pairing code, replayed transfer, altered ciphertext, truncated transfer, quota overrun, revoked peer, and restore after device replacement.
6. Add cross-platform tests for Windows and Android, then obtain independent cryptographic/security review before claiming production readiness.

## Non-goals and honest limits

- Do not design a new cipher, hash, password KDF, or handshake protocol.
- Do not claim that a successful encrypted-file round trip proves the peer network is secure.
- Do not claim protection against malware, keyloggers, screenshots, or a compromised unlocked device.
- Do not promise that revocation can delete copies already held by another person.
- Do not make a cloud service, Honeycomb operator, or friend a custodian of plaintext keys.

## Release gate

The E2EE label may be used for peer backup only after authenticated peer sessions, local encryption, metadata confidentiality, authorization enforcement, key recovery/rotation, replay resistance, and end-to-end restore tests are implemented and pass on supported platforms. Independent review is required before a strong security guarantee is advertised.
