# File Converter

A fast, local, Windows-only image and video converter built with Tauri v2, Rust, Tokio, Rayon, WebView2, and a bundled FFmpeg sidecar.

The design and pipeline invariants live in [ARCHITECTURE.md](ARCHITECTURE.md).

## Windows setup

Install these once:

1. Microsoft Visual Studio Build Tools 2022 with Desktop development with C++ and a current Windows SDK.
2. Rust using rustup with the default x86_64-pc-windows-msvc toolchain.
3. Node.js LTS. Node is only used for the Tauri development/build CLI.
4. Microsoft Edge WebView2 Runtime. It is already present on normal Windows 10/11 installations.
5. The Windows VBSCRIPT optional feature if you want the configured MSI target; NSIS builds do not need it.

Confirm the tools:

~~~powershell
rustc --version
cargo --version
node --version
npm --version
~~~

Install the local Tauri CLI dependency:

~~~powershell
npm install
~~~

## Add FFmpeg

Obtain a pinned Windows x64 FFmpeg build that includes both libx265 and libsvtav1. Rename it exactly to:

~~~text
src-tauri\binaries\ffmpeg-x86_64-pc-windows-msvc.exe
~~~

Verify the required encoders:

~~~powershell
.\src-tauri\binaries\ffmpeg-x86_64-pc-windows-msvc.exe -hide_banner -encoders |
  Select-String 'libx265|libsvtav1'
~~~

Record its version, source URL, SHA-256, build configuration, and license notices before distributing it. The executable is intentionally ignored by Git.

## Run and build

~~~powershell
npm run dev
~~~
Drop image or video files into the opened window. Outputs are written beside the inputs without overwriting existing files.


Create optimized MSI and NSIS installers with:

~~~powershell
npm run build
~~~

The first Rust build takes several minutes because Cargo compiles Tauri, WebView2 bindings, and the media crates. Later builds are incremental.
