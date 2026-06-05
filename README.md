# Windows 11 Network Speed Monitor Widget

![Screenshot](./screenshot.png)

A sleek, lightweight, frameless network speed monitor widget designed for Windows 11, built using Tauri, Vite, and TypeScript.

## Features

- **Real-time Network Monitoring:** Displays current download and upload speeds.
- **Native Look & Feel:** Designed to blend in with Windows 11 aesthetics.
- **Frameless Widget:** Runs seamlessly on your screen without window borders or title bars.
- **Lightweight:** Built with Tauri (Rust) for minimal CPU and RAM usage.

## Download

- [📥 Download Installer (.exe)](https://github.com/WayanDevs/Windows11SpeedMonitor/release/nsis/windows11speedmonitor_0.1.0_x64-setup.exe)
- [📥 Download Installer (.msi)](https://github.com/WayanDevs/Windows11SpeedMonitor/release/msi/windows11speedmonitor_0.1.0_x64_en-US.msi)


## Installation

1. Download the installer from the link above.
2. Run the `.msi` or `.exe` file to install the widget.
3. Once installed, launch the application to see the widget on your screen.

## Development Setup

To run this project locally, you will need to set up the Tauri development environment (Node.js and Rust).

### Prerequisites

- [Node.js](https://nodejs.org/)
- [Rust](https://www.rust-lang.org/tools/install)
- [pnpm](https://pnpm.io/)

### Getting Started

1. Clone the repository:
   ```bash
   git clone <your-repo-url>
   cd Windows11SpeedMonitor
   ```

2. Install frontend dependencies:
   ```bash
   pnpm install
   ```

3. Run the development server:
   ```bash
   pnpm tauri dev
   ```

4. Build for production:
   ```bash
   pnpm tauri build
   ```

## Tech Stack

- **Tauri** - Desktop app framework
- **Rust** - Backend / System interactions
- **Vite** - Frontend build tool
- **TypeScript** - UI logic

---
*Built with Tauri.*
