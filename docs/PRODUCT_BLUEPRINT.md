# Honeycomb Product Blueprint

**Product promise:** Your data. Your devices. Your people.

Honeycomb is intended to be free, open-source, local-first software that lets each person build a personal digital ecosphere across their own devices and trusted connections. The application should remain useful on its own and should not require a third-party cloud-storage provider.

This document records the product decisions agreed for the project. It is a direction and implementation plan, not a claim that every feature is already implemented.

## Product principles

- Local-first: personal data remains under the user's control.
- Privacy by default: data shared with peers is encrypted before it leaves the originating device.
- Explicit sharing: friends may store encrypted backup data without being granted permission to read it. Content sharing is a separate, opt-in choice.
- Incremental transfer: compare file content and transfer only changed data blocks where practical.
- Scheduled backup: the default protection model is a weekly scheduled backup, not continuous background synchronization. Users can also start a manual backup.
- Resilience: target three verified copies on separate devices (the user's own device plus two trusted peer devices where available). Never report three-copy protection until three copies have actually been verified.
- Honest status: distinguish implemented, experimental, unavailable, and planned functionality in the UI.

## Main dashboard tiles

The desktop home screen should become a navigable tile dashboard. Tiles must open real screens and controls; avoid decorative controls that imply unfinished functionality works.

1. **Backup** — the core protection area.
2. **Media** — personal media library and local playback, with optional modular integrations.
3. **Connections** — a social/community area.
4. **My Network** — trusted people, paired devices, peer availability, and contributed storage.
5. **Files** — browse and organize local Honeycomb-managed files.
6. **Applications** — optional integrations and add-ons.
7. **Settings** — identity, security, devices, storage allowance, and preferences.

## Backup tile

### Folder presentation

Start with nine default folders, but do not impose a nine-folder limit. Each folder can be renamed, reordered, assigned an icon, and given a user-written description.

Each folder view uses two information levels:

- **Everyday information:** folder name and a plain-language description of its contents.
- **Technical information:** total size, file count, creation date, last successful backup, and backup status.

### Protection behavior

The long-term goal is for all data deliberately brought into the Honeycomb sphere to be covered by the backup system. The user should not need to enable backup folder by folder. External folders and supported data sources can be added explicitly.

- Weekly schedule, with a user-selectable day and time.
- At the scheduled time, scan and compare the protected data.
- Encrypt new or changed content locally before peer transfer.
- Transfer only changed blocks where the file format and implementation permit it.
- If the device is offline, mark the run as missed and retry when it is online again.
- Provide a manual backup action.
- Verify integrity and copy count; show incomplete protection clearly.
- Preserve version history and provide straightforward restore to a chosen destination.
- Avoid silently deleting old versions or overwriting restored files.

A weekly schedule is the agreed default. Do not reintroduce minute-by-minute polling or continuous backup as the default behavior.

### Peer storage target

Target three verified copies on separate devices: the user's own device and two trusted peers when available. Peers store encrypted data only and do not receive decryption keys merely because they contribute storage. Peer replication, repair, and recovery must be implemented and tested before the UI claims this target is achieved.

## Media tile

- Provide a library for the user's own media files.
- Include a built-in player for supported local file formats.
- Keep the media-server layer modular; evaluate a freeware/open-source backbone such as Jellyfin.
- Allow optional integrations with third-party streaming services where their supported APIs and terms permit. Do not imply that Honeycomb can copy or back up protected streaming catalogs.
- Personal media backup remains private by default.

## Connections tile

Every Honeycomb installation automatically creates its own personal community space.

The space should support:
- A user profile and unique Honeycomb identity.
- Posts, comments, replies, and discussion feeds.
- Optional private one-to-one and group conversations.
- User-created communities around interests, projects, and topics.
- Finding and connecting with other Honeycomb spaces.
- Clear audience controls for public, connections-only, and private content.

This social layer is separate from backup storage. Private conversations and community content need their own security and retention design. Do not assume that backup peers are automatically social connections or that storage access grants content access.

## My Network tile

- Show trusted people and paired devices.
- Show online/offline and last-seen status.
- Show storage contributed and storage allocated, with clear units.
- Show the actual number of verified backup copies for protected data.
- Allow the user to manage and revoke trusted-device access.

## Files tile

- Browse local Honeycomb-managed files and folders.
- Import and organize files.
- Show clear sharing and backup status.
- Sharing individual files or folders with friends is optional and separate from encrypted backup replication.

## Applications tile

A modular directory/launcher for optional applications and integrations. Keep the core app useful without installing add-ons.

## Settings tile

- User profile and local device identity.
- Trusted devices and access revocation.
- Backup schedule and manual backup controls.
- Storage contribution and allocation limits.
- Privacy, sharing, and security preferences.

## Delivery plan

Build in small, testable increments. Do not label a release complete just because it compiles.

1. **Desktop foundation:** remove duplicated UI, add a clean tile dashboard, and implement real navigation. Keep existing local backup and restore functionality accessible.
2. **Backup experience:** folder management, metadata, weekly schedule, missed-run retry, manual run, and truthful status. Add tests for schedule calculations and retry behavior.
3. **Peer storage:** authenticated peer protocol, encrypted block transfer, manifests, integrity verification, three-copy replication, repair, and restore from peers. Test with two separate Windows devices before claiming this works.
4. **Media:** local library and playback, then optional server integrations.
5. **Connections:** local profile/community space first, then secure peer-to-peer discovery, posts, and messaging.
6. **Polish and release:** Windows 10/11 compatibility checks, clear onboarding, test coverage, signed/checksummed artifacts where feasible, and release notes that distinguish working features from planned ones.

## Development constraints

- Do not require the user to install Rust locally.
- Use GitHub Actions on `windows-latest` to run tests and build the Windows executable.
- Keep the project free and open source.
- Do not claim security-audited status unless an independent audit has actually occurred.
- Do not claim peer replication, decentralized social networking, or three-copy protection until implemented and verified.
