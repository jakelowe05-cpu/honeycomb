# Honeycomb Android preview

This is an early native Android companion preview, not the complete Honeycomb platform and not the Android Bible AI client.

## Build and install

The Android project is in `android/`. GitHub Actions builds an installable debug APK on pushes that touch the Android project or this workflow. Download the `Honeycomb-Android-APK` artifact from the corresponding Actions run.

Minimum Android version: Android 8.0 (API 26).

## What works in this preview

- Native Android dashboard and navigation.
- Backup screen.
- Android Storage Access Framework folder picker.
- Persisted read/write permission to the selected folder, stored locally on the device.

## Not implemented yet

The selected folder is **not backed up** by this preview. Encryption, snapshot creation, scheduling, retry-on-reconnect, peer pairing/replication, three-copy verification, community posts/messaging, media playback, cross-device synchronization, and the Bible AI experience are not yet connected to Android. The preview does not upload selected data to any server.

## Testing guidance

Treat this as an early UI and navigation preview only. Do not rely on it to protect important files. Keep independent backups.

The Windows Scripture/Bible AI development work is tracked separately in the `feature/scripture-library-foundation` branch and its open pull request.