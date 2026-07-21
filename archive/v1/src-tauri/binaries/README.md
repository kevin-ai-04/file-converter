# FFmpeg sidecar

Place the pinned Windows x64 FFmpeg executable here as:

~~~text
ffmpeg-x86_64-pc-windows-msvc.exe
~~~

The build must include the libx265 and libsvtav1 encoders. Confirm with:

~~~powershell
.\ffmpeg-x86_64-pc-windows-msvc.exe -hide_banner -encoders | Select-String 'libx265|libsvtav1'
~~~

Record the source URL, version, SHA-256, configuration, and applicable license notices before distributing the application. The binary itself is ignored by Git.
