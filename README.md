# Honeycomb
### Your devices. Your people. Your own digital world.

**Honeycomb is a free, open-source project exploring a more personal, decentralized way to protect and manage digital life.**

The idea is simple: people should have more control over their own files, devices, identity, and the tools they use. Instead of putting everything in one company's cloud, Honeycomb aims to let people build a trusted network around devices they control.

## What is available today

The current codebase is an early Windows desktop prototype. It includes:

- Local encrypted folder snapshots.
- Automatic change detection and backup while the app is running.
- Snapshot history and restore to a selected folder.
- A locally stored device identity protected by a passphrase.
- Experimental direct pairing between two Honeycomb devices.

**Important:** pairing is not the same as backup replication. The current prototype does not yet provide automatic encrypted backup storage on friends' devices, storage reservations, a complete friend-management portal, or a production-ready peer recovery network. It has not undergone an independent security audit. Do not rely on it as your only backup.

## The bigger Honeycomb idea

The long-term goal is a welcoming personal digital home with areas for:

- **My Space** — a personal home for apps and tools.
- **My People** — friends, family, and trusted connections.
- **My Files** — documents and personal content.
- **My Protection** — encrypted backup and recovery.
- **My Media** — personal music and video libraries.
- **My World** — applications, integrations, and community spaces.

We also want to explore a trusted-device backup mesh: people contribute agreed storage to protect one another's encrypted data. That network, along with Android support and the planned Bible AI tool inside My Space, remains future development—not a feature of the current Windows prototype.

## Get involved

Honeycomb is free to use and open to contributors. We are looking for developers, security-minded reviewers, and practical testers who can help shape the project.

- Browse the source: https://github.com/jakelowe05-cpu/honeycomb
- Report bugs or suggest features: https://github.com/jakelowe05-cpu/honeycomb/issues
- Follow development and Windows builds: https://github.com/jakelowe05-cpu/honeycomb/actions

When a Windows build finishes successfully, download the `Honeycomb-Windows-x64` artifact from its Actions run. Tagged, tested releases will also be published on the Releases page: https://github.com/jakelowe05-cpu/honeycomb/releases

## Safety before testing

Use non-critical test files first. Keep a separate backup of anything important. Choose a strong, unique passphrase and do not share it. Test restoring a snapshot before trusting the backup process. Pair only with a device you control or explicitly trust.

Honeycomb is a work in progress. The goal is to build it in the open, make it easy to replicate, and keep control in the hands of the people who use it.

**Free to use. Open to build upon. Your devices. Your people. Your Honeycomb.**
