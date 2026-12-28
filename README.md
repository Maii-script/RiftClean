# RiftClean

<p align="center">
  <img src="16784b78-a218-4b35-99af-2707f75b31ea.png" alt="RiftClean Screenshot" width="750" />
</p>

<p align="center">
  <b>English</b> | <a href="README.es.md">Español</a>
</p>

An ultra-lightweight and fast disk & cache cleaner for **Windows 11**, built with **Rust + Tauri v2 + React** and featuring a dark UI inspired by the Riot Games client.

## Features
- **Ultra-lightweight:** ~2 MB installer (no Electron bloat).
- **Dry Run Mode:** Enabled by default so you can preview exactly what will be removed before deleting anything.
- **Deep Cleaning:** Windows temp files, GPU shader caches (NVIDIA/DirectX), Chromium browser caches (without touching passwords or sessions), game launcher caches (Steam, Riot, Discord), and leftover detection for uninstalled apps.
- **Parallel Scanning:** Multi-threaded Rust engine for fast disk analysis.

## Download
Head to the [**Releases**](https://github.com/Maii-script/RiftClean/releases) page and download `RiftClean_0.1.0_x64-setup.exe`.

> **Windows SmartScreen Note:** Because this is an open-source project without a paid code-signing certificate, Windows may display *"Windows protected your PC"*. Click **"More info" → "Run anyway"**.

## Build from source
Requirements: [Rust](https://rustup.rs/) and [Node.js LTS](https://nodejs.org/).

```bash
npm install
npm run tauri dev    # Development mode
npm run tauri build  # Build .exe installer
