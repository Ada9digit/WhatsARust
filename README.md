# WhatsARusT

**A native Windows messaging desktop project with a custom interface and Rust core.**

The target architecture is a WhatsARusT-owned HTML/CSS/JavaScript interface rendered by Servo, with a Rust native host and a separately reviewed WhatsApp protocol adapter. The custom client is not a wrapper around WhatsApp Web and does not load `https://web.whatsapp.com/`.

## Current implementation status

The `feature/native-custom-ui` branch contains the first UI/native-host milestone:
- Custom WhatsARusT interface bundled with the Rust application.
- Rust loopback server and native window controls.
- Servo renderer build workflow.

The protocol adapter is not connected. Authentication, message synchronization, message delivery, attachments, calls, and screen sharing are not implemented. The UI does not display fabricated chats or claim to be connected to WhatsApp.

## Build

See [rust-servo/README.md](rust-servo/README.md) for Windows x64 build requirements and instructions. Servo must be built separately using the pinned revision; then build the Rust launcher with Cargo.

## Existing implementations

The repository still contains the earlier browser extension/native host and Electron/WhatsApp Web code under `extension/`, `native-host/`, `installer/`, and `desktop/` for reference. The `feature/native-custom-ui` launcher does not use those components.

## Security and compatibility

The WhatsApp protocol adapter has not been selected. Unofficial protocol libraries require security, maintenance, compatibility, and terms review before use. Do not enter account credentials into the current prototype.

## License

See [LICENSE](LICENSE).
