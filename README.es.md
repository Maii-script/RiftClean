# RiftClean
<p align="center">
  <img src="16784b78-a218-4b35-99af-2707f75b31ea.png" alt="Captura de pantalla de RiftClean" width="750" />
</p>

Limpiador y analizador profundo de discos para **Windows 11**, ultra ligero y rápido, construido con **Rust + Tauri v2 + React** y con una interfaz oscura inspirada en el cliente de Riot Games.

## Características
- **Ultra ligero:** Instalador de ~2 MB (sin el peso de Electron).
- **Modo Simulación (Dry Run):** Activado por defecto para revisar exactamente qué se va a borrar antes de tocar un solo archivo.
- **Limpieza profunda:** Temporales de Windows, caché de shaders GPU (NVIDIA/DirectX), cachés de navegadores Chromium (sin tocar contraseñas ni sesiones), cachés de launchers (Steam, Riot, Discord) y detección inteligente de residuos de apps desinstaladas.
- **Escaneo paralelo:** Motor en Rust multihilo para analizar discos rápidamente.

## Descarga
Ve a la sección de [**Releases**](https://github.com/Maii-script/RiftClean/releases) y descarga `RiftClean_0.1.0_x64-setup.exe`.

> **Nota sobre Windows SmartScreen:** Al ser un proyecto open source sin certificado de firma digital de pago, Windows podría mostrar *"Windows protegió su PC"*. Haz clic en **"Más información" → "Ejecutar de todas formas"**.

## Compilar desde el código fuente
Requisitos: [Rust](https://rustup.rs/) y [Node.js LTS](https://nodejs.org/).

```bash```
npm install
npm run tauri dev    # Modo desarrollo
npm run tauri build  # Generar instalador .exe
