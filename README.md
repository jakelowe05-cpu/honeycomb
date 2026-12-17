# Honeycomb

**Your data. Your devices. Your people.**

Honeycomb is free, open-source software in development for a personal digital space built around local ownership, trusted devices, and privacy.

## Current development build

This branch adds a first usable personal-workspace layer.

### Windows desktop
- Create and save a local profile (display name, about, optional location).
- Import files into the Honeycomb Files area.
- Create and edit plain-text documents.
- Open imported files with the computer's default application.
- Import photos, audio, and video into My Media and open them with the computer's default player.
- Encrypted local snapshots and restore are available. The default backup source is the complete Honeycomb Space folder, including the local profile, Files, and Media. Choose a separate backup repository location (ideally another drive) to keep the backup independent of the workspace.

The desktop workspace is stored under `%APPDATA%\Honeycomb\Space\` on Windows (or the user's home directory on other desktop platforms).

### Android
- Create and save a local profile.
- Create and edit plain-text documents.
- Import and remove files in My Files.
- Add image, audio, and video items to My Media and open them with compatible apps on the device.
- Capture a full-resolution photo through the Android camera app; the captured photo is added to My Media and saved under Pictures/Honeycomb.

Android media selection keeps a local content-URI reference and its granted read permission; it does not copy every selected media item into Honeycomb's private storage.

## Scripture Library (new prototype)

The Windows desktop workspace now includes a **Scripture Library** tile with three research views:

- **God's promises:** a small, curated starter set with Bible references, quoted KJV text, intended recipients, context, and a short explanation.
- **Angel encounters:** selected biblical accounts with notes about what happens in each encounter.
- **AI principles:** proposed interaction principles with supporting passages and an explanation of the analogy.
- **Complete texts:** import and search local UTF-8 Bible and ancient-text files. The first integrated Bible edition is the public-domain-in-the-U.S. King James Version (1769 standardized text, 66 books). The Scripture Library downloads and installs the complete KJV chapter-text ZIP from eBible.org and offers 1 Enoch separately in R. H. Charles's 1917 English translation from Project Gutenberg. Both are stored locally in Honeycomb Space and searchable offline. 1 Enoch is identified as an additional ancient Jewish text, not silently merged into the 66-book KJV.

This is a research prototype, not yet a conversational AI chatbot. Scripture Research retrieves matching local text and displays source filenames and line numbers; it does not generate AI explanations. A model-backed conversational layer remains future work. The entries are not the complete 7,487-promise catalogue. That historical count and its classifications must be independently checked before being presented as a verified total. The angel examples are also not yet exhaustive.

The research methodology and safeguards are documented in [SCRIPTURE_RESEARCH_METHOD.md](docs/SCRIPTURE_RESEARCH_METHOD.md). The feature is currently on the `feature/scripture-library-foundation` branch and has not been merged into the main release.

The KJV 66-book edition is the primary Bible source. 1 Enoch is a distinct supplementary ancient text with a different canonical status across religious traditions; the app keeps the collections clearly separated.

## Still not implemented

This is not yet the complete Honeycomb vision. In particular:
- No public/discoverable profile, friend discovery, social feed, posts, comments, groups, or messaging.
- No built-in photo/audio/video player or editor; supported items open in compatible system apps.
- The Windows personal workspace is not yet automatically included in backup snapshots.
- Android folder selection is only a saved folder permission. Android encrypted backup, scheduling, restore, device pairing, and peer replication are not implemented.
- Windows peer backup is still experimental and does not provide automatic multi-peer replication, internet discovery, or verified three-copy protection.
- No independent security audit has been performed.

Do not rely on this development build as your only backup. Keep independent copies of important data.

## Build

Windows builds run in GitHub Actions on `windows-latest`; no local Rust installation is required. Android APK builds run in GitHub Actions on Ubuntu with Java 17 and the Android SDK.

Repository: https://github.com/jakelowe05-cpu/honeycomb


## The Promise Project — Bible AI tile

The Scripture feature is now presented as one **Bible AI** application tile inside Honeycomb. It includes a conversational interface and a model connection using the OpenAI-compatible chat-completions format.

### Connecting an AI model

- **Local option:** install Ollama, download a model such as qwen2.5:7b, start Ollama, and keep the default endpoint at http://127.0.0.1:11434/v1/chat/completions. Enter the exact model name installed on your computer.
- **Hosted option:** enter a trusted provider's OpenAI-compatible chat-completions endpoint, model name, and API key. The provider may charge for use and will process the prompts it receives.
- The API key is held in application memory for the current session and is not written into the saved conversation.
- If no model server or provider is configured, the chat cannot generate an answer. The installer does not include a multi-gigabyte language model.

### Promise Project foundations

The system prompt and local retrieval are built around the original project:
- Investigate the historical 7,487-promises classification; do not claim the count or catalogue is complete or independently verified.
- Record audience, conditions, covenant setting, literary context, and qualifications for each promise.
- Study angel-human encounters as a source for ethical reflection about communication and conduct, without claiming AI is angelic.
- Put truth ahead of reassurance; separate quotation, summary, historical claims, interpretation, and modern application.
- Preserve human agency, avoid coercion and dependency, admit uncertainty, and never claim divine authority or new revelation.

The chat retrieves relevant material from the locally installed KJV and 1 Enoch texts and the curated starter records. Conversation history is saved under Honeycomb Space / Bible AI. Imported texts and conversations are part of the user's local Space backup.

### Current research status

The promise catalogue and angel-encounter catalogue are not complete. The current curated promise and encounter records are starter material. Search is currently line-based rather than a fully verse-aware concordance; some imported text citations are filename and line number. A complete, audited 7,487-promise dataset, exhaustive encounter catalogue, verse-aware parser, source review workflow, and more extensive testing remain future work.


## Honeycomb application layers (early foundation)

Honeycomb now has an initial local application registry and tile manager on the `feature/scripture-library-foundation` branch.

- App manifests are JSON files selected by the user. The installer validates IDs, runtime declarations, URLs, and relative entrypoint paths before registering a tile.
- Installed app records are stored in `%APPDATA%\\Honeycomb\\Space\\applications\\registry.json` on Windows.
- Each installed app receives a separate data directory under `applications/installed/<app-id>`. Uninstalling a tile deliberately retains that data directory.
- The built-in Bible AI / Promise Project is registered as a Honeycomb module.
- Web manifests can launch an HTTPS or HTTP URL in the system browser.
- The application manager displays runtime support honestly. Windows compatibility, Linux containers, and Android emulation are declared extension points only; their runtime engines are not included in this build.
- Existing winget buttons in the freeware catalogue still install normal Windows programs outside Honeycomb's tile runtime. They are not yet wrapped or emulated inside a tile.

### Example web app manifest

```json
{
  "id": "org.example.my-web-app",
  "name": "My Web App",
  "description": "A web app launched from a Honeycomb tile.",
  "version": "1.0.0",
  "runtime": "web",
  "launch_url": "https://example.com"
}
```

This is a first registry/manifest milestone, not yet a universal package installer or emulator. Do not install manifests from sources you do not trust; later package formats will need signing, sandbox enforcement, runtime permission prompts, and update verification before executing third-party code.


## Integration-first development track

The next architecture step is to reuse established open-source systems rather than recreate messaging, AI serving, and encrypted replication protocols inside Honeycomb. See [the integration-first architecture](docs/INTEGRATION_FIRST_ARCHITECTURE.md) for the boundaries, security cautions, and test gates.

- **Community:** an importable Element/Matrix launcher is provided at [examples/element-community.json](examples/element-community.json). It opens the Element web client; users choose a Matrix homeserver. This is not a bundled Honeycomb homeserver or a claim that community networking is already hosted by Honeycomb.
- **Bible AI:** remains a native Honeycomb module using a user-configured local Ollama server or compatible hosted model endpoint. No AI model is bundled.
- **Encrypted peer storage:** Syncthing is being evaluated as an adapter, but its untrusted-device encryption feature is currently marked beta/testing-only by its maintainers. It is not yet the production backup engine for Honeycomb.
