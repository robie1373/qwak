# Qwak - P2P Secure Discord Clone

Qwak is a lightweight, high-performance P2P communication platform built with Rust, Tauri v2, and React. It leverages Tailscale for secure, zero-config networking and NAT traversal.

## Features

- **P2P Text Chat:** Decentralized messaging directly between peers on your tailnet.
- **Voice Channels:** Low-latency voice communication via WebRTC and `cpal`.
- **Screen Sharing:** High-performance desktop sharing using the Windows Graphics Capture API.
- **Tailscale Integration:** Automatic peer discovery across your private network.
- **Security:** End-to-end encrypted by Tailscale's WireGuard-based overlay.

## Tech Stack

- **Backend:** Rust (Tokio, WebRTC-rs, CPAL, Windows-Capture)
- **Framework:** Tauri v2 (Cross-platform native bridge)
- **Frontend:** React, TypeScript, Tailwind CSS v4
- **Network:** Tailscale (WireGuard)

## Getting Started

### Prerequisites

1.  **Tailscale:** Ensure Tailscale is installed and authenticated on your machine.
2.  **Rust:** Install the Rust toolchain (Cargo, rustc).
3.  **Node.js:** Install Node.js (v20+ recommended).
4.  **Windows Build Tools:** Ensure C++ build tools are installed for native dependency compilation.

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
