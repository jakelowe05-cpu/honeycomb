# Honeycomb

**Your data. Your devices. Your people.**

Honeycomb is intended to become free, open-source, local-first software for encrypted backup and sharing across a person's own devices and trusted peers.

## Current Windows preview

The Windows desktop preview currently includes:

- Encrypted local folder snapshots using Argon2id and XChaCha20-Poly1305.
- Snapshot history, restore, and SHA-256 verification of restored files.
- A weekly local backup scheduler. Honeycomb must remain open for the scheduled job to run.
- Device identities stored encrypted locally.
- One-time trusted-device pairing using a shared pairing code.
- Experimental transfer of a complete encrypted backup repository to an already-paired device over a direct TCP connection.
- The replica is stored in a new folder on the receiving device. Each received file is checked against its SHA-256 digest before the replica is finalized.
- The peer-transfer channel uses Noise encryption and checks each device's signing key against the saved trusted-device list. The backup/vault passphrase is not sent to the peer.

The Android app is currently a user-interface preview with folder selection only. Android encryption, restore, pairing, and peer backup transfer are not implemented.

## First two-computer LAN test

Use two Windows computers on the same trusted private LAN. Do not expose the pairing or transfer ports to the public internet.

### 1. Prepare the sender

1. Launch Honeycomb on both computers.
2. On each computer, open **My Network** and create a device identity. Each computer has its own device passphrase. Keep these private.
3. On the sender, open **Backup**. Choose a small test folder and a separate backup-repository folder. Create a snapshot using a backup passphrase of at least 12 characters. Remember this backup passphrase; it is not transmitted during peer transfer.

### 2. Pair the computers

1. On the sender, open **My Network** and choose **Generate** beside the one-time pairing code. Share that code with the receiver using a separate trusted channel.
2. On the receiving computer, enter the same code, leave **Wait for invitations on** at `0.0.0.0:45820`, enter that computer's own device passphrase, and choose **Accept invitation on this computer**. It will wait for the sender.
3. On the sending computer, enter the receiver's LAN address followed by `:45820` (for example, `192.168.1.25:45820`), enter the sender's own device passphrase, and choose **Connect using invitation code**.
4. Refresh the trusted-device list on both computers. Give the other computer a friendly name so it is easy to recognize later. The pairing and backup-transfer addresses have separate fields and ports.

Allow Honeycomb through Windows Firewall on **Private networks only** if Windows asks. Do not create a public internet port-forward.

### 3. Send the encrypted backup

1. On the receiving computer, open **My Network**, choose a folder where the replica should be stored, leave **Listen on** at `0.0.0.0:45821`, enter that computer's device passphrase, and choose **Choose destination and wait for backup**.
2. On the sender, choose the trusted person/device by its friendly name. Enter the receiver's LAN address followed by `:45821`. Browse to the backup repository, choose **Estimate backup transfer size** to see file count and total size, enter the sender's device passphrase, and choose **Send backup copy to selected device**.
3. Wait for the sender's success acknowledgement and the receiver's message showing the verified file count and stored size. The receiver creates a new `Honeycomb-replica-...` folder inside the destination folder.

### 4. Verify restore

On the receiving computer, open **Backup**, set the repository path to the newly created `Honeycomb-replica-...` folder, enter the original backup passphrase, and refresh snapshot history. Restore the selected snapshot to a new empty folder. Compare the restored test files with the originals.

## Important limitations

This is an early experimental peer-backup feature, not the finished Honeycomb mesh.

- Peer replication is manual and one transfer at a time. The weekly scheduler currently creates local snapshots only; it does not automatically send them to peers.
- A received replica is an independent folder. There is no automatic deletion/update synchronization, retry queue, storage quota negotiation, or replica-health dashboard.
- Each peer must be manually paired and reachable over the LAN. There is no internet-wide peer discovery, NAT traversal, relay, or mobile peer transport.
- There is no three-copy policy or proof that three replicas exist.
- Android does not yet perform encrypted backup or peer transfer.
- The protocol and overall application have not undergone an independent security audit.

Keep separate backups of important files and test with disposable sample data first. Do not make Honeycomb your only backup. Never share your device passphrase or backup passphrase with a storage peer.
