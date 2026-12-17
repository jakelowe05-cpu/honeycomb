# Honeycomb Product Blueprint

**Product promise:** Your data. Your devices. Your people.

Honeycomb is intended to be free, open-source, local-first software that lets each person build a personal digital ecosphere across their own devices and trusted connections. The application should remain useful on its own and should not require a third-party cloud-storage provider.

This document records the product decisions agreed for the project. It is a direction and implementation plan, not a claim that every feature is already implemented.

## Product principles

- Local-first: personal data remains under the user's control.
- Privacy by default: data shared with peers is encrypted before it leaves the originating device.
- Explicit sharing: friends may store encrypted backup data without being granted permission to read it. Content sharing is a separate, opt-in choice.
- Separate backup trust from social trust: a backup partner is not automatically a friend, contact, or content-sharing recipient.
- Separate private and shared spaces: one Honeycomb identity can contain a private personal space and one or more explicitly shared spaces. These are permission boundaries, not merely visual folders.
- Least privilege: access is granted per person, file/folder, and action; storage contribution never grants content access.
- Incremental transfer: compare file content and transfer only changed data blocks where practical.
- Scheduled backup: the default protection model is a weekly scheduled backup, not continuous background synchronization. Users can also start a manual backup.
- Resilience: target three verified copies on separate devices (the user's own device plus two trusted peer devices where available). Never report three-copy protection until three copies have actually been verified.
- Honest status: distinguish implemented, experimental, unavailable, and planned functionality in the UI.

## Identity, accounts, and spaces

Honeycomb should offer a simple onboarding choice between a **Private account** and a **Shared account**, while avoiding the need for a person to maintain two unrelated logins.

- A Private account is the user's personal space. It is private by default and visible only to its owner and devices they authorize.
- A Shared account/space is a deliberately collaborative space for selected people, such as family, friends, or a project group. Members can access only the content and actions granted to them.
- A user may have both a private space and shared spaces under one Honeycomb identity, and may participate in shared spaces owned by other people.
- Shared spaces must have their own membership list, permissions, storage accounting, encryption keys, and activity history.
- Do not silently move private files into a shared space. Sharing must be an explicit action with a clear audience and permission summary.
- Support inviting, accepting, declining, removing, and revoking members. Explain what happens to locally cached or previously downloaded copies when access is revoked; revocation cannot make a recipient forget a copy they already downloaded.
- Shared-space ownership and administration must be distinct from backup-peer status. A person can be a backup storage partner without being a shared-space member, and vice versa.

## Main dashboard tiles

The desktop home screen should become a navigable tile dashboard. Tiles must open real screens and controls; avoid decorative controls that imply unfinished functionality works.

1. **My Space** — the personal home and private environment.
2. **My People / Connections** — friends, family, communities, invitations, and conversations.
3. **My Files** — browse, organize, protect, and selectively share files.
4. **My Protection** — encrypted backup and recovery.
5. **My Media** — personal media library and local playback.
6. **My World** — optional applications, tools, integrations, and community features.
7. **My Network** — trusted devices, backup partners, and storage contributions.
8. **Settings** — identity, security, devices, storage allowance, and preferences.
9. **Scripture Library** — an optional, source-first research library for biblical promises, angel-human encounters, and proposed AI conduct principles.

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
- Transfer only changed blocks where the implementation permits it.
- If the device is offline, mark the run as missed and retry when it is online again.
- Provide a manual backup action.
- Verify integrity and copy count; show incomplete protection clearly.
- Preserve version history and provide straightforward restore to a chosen destination.
- Avoid silently deleting old versions or overwriting restored files.
- Include private files and shared-space data in backup according to their separate policies and access boundaries. Backing up a shared space must not convert it into a public space or grant backup peers permission to read it.

A weekly schedule is the agreed default. Do not reintroduce minute-by-minute polling or continuous backup as the default behavior.

### Peer storage target

Target three verified copies on separate devices: the user's own device and two trusted peers when available. Peers store encrypted data only and do not receive decryption keys merely because they contribute storage. Peer replication, repair, and recovery must be implemented and tested before the UI claims this target is achieved.

Storage partners need a clear reservation and quota workflow when they are added. Show the estimated complete backup size, the amount each peer agrees to reserve, existing allocations, available capacity, and whether the target can be met. Never over-allocate a peer's storage.

## Media tile

- Provide a library for the user's own media files.
- Include a built-in player for supported local file formats.
- Keep the media-server layer modular; evaluate a freeware/open-source backbone such as Jellyfin.
- Allow optional integrations with third-party streaming services where their supported APIs and terms permit. Do not imply that Honeycomb can copy or back up protected streaming catalogs.
- Personal media backup remains private by default.
- Allow selected media to be shared into a shared space or directly with chosen friends, with explicit view/download permissions.

## Connections tile

Every Honeycomb installation automatically creates its own personal community space.

The space should support:
- A user profile and unique Honeycomb identity.
- Posts, comments, replies, and discussion feeds.
- Optional private one-to-one and group conversations.
- User-created communities around interests, projects, and topics.
- Finding and connecting with other Honeycomb spaces.
- Clear audience controls for public, connections-only, shared-space members, and private content.
- Invitations and membership management for shared spaces.

This social layer is separate from backup storage. Private conversations and community content need their own security and retention design. Do not assume that backup peers are automatically social connections or that storage access grants content access.

## My Network tile

- Show trusted people and paired devices.
- Show online/offline and last-seen status where available.
- Show storage contributed and storage allocated, with clear units.
- Show the actual number of verified backup copies for protected data.
- Allow the user to manage and revoke trusted-device access.
- Show backup-partner status separately from social-friend and shared-space membership.
- Make it clear which devices can store encrypted backup data and which people can actually access shared content.

## Files tile and friend sharing

Files and folders should support deliberate, understandable sharing without weakening the private-by-default model.

- Browse local Honeycomb-managed files and folders.
- Import, create, edit, rename, move, and organize files.
- Show clear sharing and backup status for each item.
- Share an individual file or selected folder with one friend or a shared space.
- Offer permission levels such as view/download, contribute/upload, and edit where supported. Do not grant edit permission by default.
- Allow links/invitations to be limited to named Honeycomb identities; optional expiring or revocable invitations may be provided.
- Show who has access, what they can do, and when access was granted.
- Let owners change permissions or revoke future access.
- Keep backup replication separate: a friend storing an encrypted backup receives no file-browsing permission, no decryption key, and no automatic access to the owner's private account.
- Use separate encryption keys and access-control lists for private spaces, shared spaces, and direct shares. Do not reuse a backup encryption key as a content-sharing key.
- Explain that revoking access prevents future access through Honeycomb but cannot erase files a recipient already downloaded or copied.

## Applications tile

A modular directory/launcher for optional applications and integrations. Keep the core app useful without installing add-ons.

## Settings tile

- User profile and local device identity.
- Private account and shared-space management.
- Trusted devices and access revocation.
- Backup schedule and manual backup controls.
- Storage contribution and allocation limits.
- Privacy, sharing, membership, and security preferences.
- Clear controls for export, account recovery, and deletion policies as those capabilities are implemented.

## Scripture Library

The Scripture Library is a distinct optional application area within Honeycomb. It should use Honeycomb's local-first storage and backup capabilities without making the research dependent on Honeycomb-specific formats.

Initial sections:
- **God's promises:** passage, translation, speaker, audience, context, conditions, category, and carefully qualified application.
- **Angel encounters:** passage, participants, what the text records, human response, stated purpose, and interpretive notes.
- **AI principles:** proposed modern behavior rules, supporting passages, reasoning, limitations of the analogy, and practical tests.

Research safeguards:
- Treat the 7,487 figure associated with Everek R. Storms as a historical classification to investigate, not an already verified universal count.
- Do not turn every command, proverb, prediction, or human promise into a promise from God.
- Do not universalize promises made to a named person or covenant community without explaining the original audience and context.
- Clearly distinguish biblical text, historical research, interpretation, and modern ethical application.
- Do not equate AI with angels, claim spiritual authority, or present generated text as revelation.
- Record Bible translation provenance and licensing before adding copyrighted texts.
- Keep the research exportable in documented, non-proprietary formats.

The first desktop prototype contains a curated starter set and local search only. It is not a complete promise catalogue and does not yet generate AI answers. Android parity, a structured editable database, citations, human review workflow, and AI retrieval are future stages.

## Delivery plan

Build in small, testable increments. Do not label a release complete just because it compiles.

1. **Personal workspace foundation:** reliable profiles, local files/folders, document editing, media importing, Android camera capture, and real navigation on desktop and Android.
2. **Sharing and identity foundation:** define identity and key ownership; implement private space, shared spaces, invitations, membership, per-item permissions, direct friend sharing, revocation, and access-history tests. Keep backup-partner trust separate.
3. **Backup experience:** folder management, metadata, weekly schedule, missed-run retry, manual run, and truthful status. Include Honeycomb-managed files and shared-space data with correct access boundaries.
4. **Peer storage:** authenticated peer protocol, encrypted block transfer, manifests, integrity verification, three-copy replication, repair, and restore from peers. Test with two separate devices before claiming this works.
5. **Media:** local library and built-in playback, then optional server integrations and controlled media sharing.
6. **Connections:** personal profiles, secure discovery, feeds, comments, communities, and messaging with explicit audience controls.
7. **Scripture Library foundation:** build and review the promise and angel-encounter catalogues, document AI principles with traceable biblical reasoning, and add local search before connecting any generative model.
8. **Polish and release:** Windows 10/11 and Android compatibility checks, clear onboarding, test coverage, signed/checksummed artifacts where feasible, and release notes that distinguish working from planned features.

## Development constraints

- Do not require the user to install Rust locally.
- Use GitHub Actions on `windows-latest` to run tests and build the Windows executable.
- Keep the project free and open source.
- Do not claim security-audited status unless an independent audit has actually occurred.
- Do not claim peer replication, decentralized social networking, sharing security, or three-copy protection until implemented and verified.
