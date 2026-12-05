# Honeycomb Android preview

This is the first native Android client scaffold for Honeycomb.

## Build

The Android project is in `android/`. GitHub Actions builds an installable debug APK on pushes that touch the Android project or its workflow. Download the `Honeycomb-Android-APK` artifact from the corresponding Actions run.

## What works in this preview

- Native Android dashboard and navigation.
- Backup screen.
- Android Storage Access Framework folder picker.
- Persisted read/write permission to the selected folder, stored locally on the device.

## Not implemented yet

The selected folder is **not backed up** by this preview. Encryption, snapshot creation, scheduling, retry-on-reconnect, peer pairing/replication, three-copy verification, community posts/messaging, media playback, and cross-device synchronization are not yet connected to Android. The preview does not upload selected data to any server.

Minimum Android version: Android 8.0 (API 26).