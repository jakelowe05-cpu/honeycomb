# Honeycomb integration-first architecture

Status: implementation plan and first importable community tile. This document does not claim that the full integrations are complete.

## The rule

Honeycomb remains the local-first home screen, identity/workspace boundary, and app launcher. It should adopt mature projects for complex capabilities instead of reimplementing whole protocols. Integrations must be optional, replaceable, and clearly labeled when they depend on an external server or service.

## First integration choices

### Scripture-guided AI — existing Honeycomb module

Keep the Promise Project / Bible AI as a native Honeycomb module. It already has the OpenAI-compatible chat client, local retrieval against installed KJV and supplementary 1 Enoch texts, and locally stored conversation history. A model is not bundled: users must configure a local Ollama server or a compatible hosted endpoint. The next work is quality/testing and a clear first-run model setup, not building another chat engine.

### Community and messaging — Matrix, with Element as the client

Use the Matrix protocol rather than inventing a Honeycomb-only messaging protocol. Element is the initial web client tile; Matrix homeservers provide accounts, rooms, federation, and message transport. A user may choose a homeserver. The Element tile in `examples/element-community.json` is an importable launcher, not a bundled server and not a claim that Honeycomb has its own federated community service yet.

A later Honeycomb release can offer an optional self-hosted homeserver deployment profile. Do not silently create public rooms, upload contacts, or imply that the Element web client itself provides a private homeserver.

### Trusted-device backup — evaluate Syncthing and retain Honeycomb's peer protocol as fallback

Syncthing is a mature synchronization engine and exposes a documented local REST API. Its encrypted "untrusted device" folder mode is particularly relevant because a storage peer can hold encrypted content without seeing filenames or plaintext. However, Syncthing currently labels this mode beta/testing-only. It also leaks approximate file sizes and change timing, and its versioning is not a complete backup policy by itself.

Therefore:
- Do not make Syncthing's beta encrypted-folder mode the only protection for important files.
- Prototype it behind an experimental adapter and test restore, quota enforcement, offline behavior, and recovery before relying on it.
- Keep Honeycomb's own encrypted snapshot/peer-transfer path available until the adapter passes those tests.
- Never count a peer as a verified replica until a complete copy has been checked.
- Keep backup-storage permission separate from permission to browse or share the owner's files.

### Application tiles

The existing JSON manifest registry can launch web apps. It is a launcher, not an emulator. Native Windows, Linux-container, and Android-emulation runtimes remain separate future projects requiring packaging, permissions, sandboxing, signing, and update verification.

## Practical build sequence

1. Windows: verify Bible AI chat and local Scripture retrieval on a clean profile; improve first-run model setup and error messages.
2. Windows: import and launch the Element community tile; verify a user can select a homeserver and sign in without Honeycomb collecting credentials.
3. Backup: build a Syncthing adapter proof-of-concept using a dedicated test folder and two test devices; exercise untrusted encrypted folders only as an experiment while the upstream feature remains beta.
4. Add explicit capacity reservations, agreement accounting, integrity checks, and restore verification in Honeycomb's UI only after the underlying adapter exposes reliable measurements.
5. Port the proven workflows to Android; do not label the Android preview as backup-capable until it can create, verify, and restore encrypted copies.

## Security and release gates

- No credentials in logs, manifests, or source control.
- No third-party code execution from a tile without a reviewed trust model.
- No public community room or sharing action without explicit user choice.
- Backups must be restorable and integrity-verified, not merely uploaded or synchronized.
- Test interruption, duplicate transfers, quota exhaustion, disk-full conditions, key loss, and peer revocation.
- Keep independent backups during testing. This integration plan is not a security audit.
