# Qwak - P2P Secure Discord Clone

Qwak is a lightweight, high-performance P2P communication platform built with Rust, Tauri v2, and React. It leverages Tailscale for secure, zero-config networking and NAT traversal.

## Cross-Platform Status

| Feature | Windows | macOS | Linux |
|---------|---------|-------|-------|
| P2P Text Chat | ✅ | ✅ | ✅ |
| Voice Channels | ✅ | ✅ | ✅ |
| Screen Sharing | ✅ | 🚧 (Stubbed) | 🚧 (Stubbed) |
| Peer Discovery | ✅ | ✅ | ✅ |

*Note: Screen sharing currently uses the Windows Graphics Capture API and is only available on Windows in this prototype.*

## Getting Started

- **Backend:** Rust (Tokio, WebRTC-rs, CPAL, Windows-Capture)
- **Framework:** Tauri v2 (Cross-platform native bridge)
- **Frontend:** React, TypeScript, Tailwind CSS v4
- **Network:** Tailscale (WireGuard)

## Getting Started

### Prerequisites

1.  **Tailscale:** Ensure Tailscale is installed and authenticated on all machines.
2.  **Rust:** Install the Rust toolchain (Cargo, rustc).
3.  **Node.js:** Install Node.js (v20+ recommended).

#### Platform-Specific Dependencies

**Windows:**
- C++ build tools (MSVC).

**Linux (Ubuntu/Debian):**
```bash
sudo apt-get update
sudo apt-get install -y \
    libwebkit2gtk-4.1-dev \
    build-essential \
    curl \
    wget \
    file \
    libssl-dev \
    libgtk-3-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    libasound2-dev
```

**macOS:**
- Xcode Command Line Tools: `xcode-select --install`

### Installation

1.  Clone the repository:
    ```bash
    git clone https://github.com/user/qwak.git
    cd qwak
    ```

2.  Install frontend dependencies:
    ```bash
    cd qwak-client
    npm install
    ```

3.  Run the application in development mode:
    ```bash
    npm run tauri dev
    ```

## Project Structure

- `qwak-core/`: Shared Rust library containing networking, audio, and video capture logic.
- `qwak-client/`: The main application workspace.
    - `src/`: React frontend components.
    - `src-tauri/`: Tauri native backend and command handlers.
- `TODO.md`: Roadmap and future features (including SSH key authentication).

## Testing

Run workspace-wide Rust tests:
```bash
cargo test --workspace
```

Run frontend tests:
```bash
cd qwak-client
npm test
```

## License

MIT
