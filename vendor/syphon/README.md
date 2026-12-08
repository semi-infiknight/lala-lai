# Vendored Syphon framework core

This directory contains a subset of the open-source [Syphon framework]
(upstream commit `f476167a45b8034a3c2069ec0f3d2553da81fba`), licensed under the
BSD-style license in `License.txt` (copyright 2010 bangnoise / vade).

Syphon is how QLab exchanges video with other macOS apps. Lala Lai vendors the
GL/Metal-free core (server base, client base, server directory, CFMessagePort
messaging) and compiles it in `src-tauri/build.rs` with the `cc` crate on macOS
only. `lala_syphon.m` / `lala_syphon.h` are Lala Lai's own shim exposing the
core to Rust as plain C functions; `lala_prefix.h` replaces the framework's
Xcode prefix header.

Compiled files: `SyphonServerBase`, `SyphonServerDirectory`,
`SyphonServerConnectionManager`, `SyphonClientBase`, `SyphonClientConnectionManager`,
`SyphonCFMessageSender`, `SyphonCFMessageReceiver`, `SyphonMessageSender`,
`SyphonMessageReceiver`, `SyphonMessageQueue`, `SyphonMessaging`,
`SyphonPrivate`, `SyphonDispatch`, plus the `lala_syphon` shim.

Not vendored (GL/Metal renderers and image wrappers): Lala Lai publishes by
wrapping its own GL texture in the server's IOSurface (`CGLTexImageIOSurface2D`)
and receives by reading the client's IOSurface on the CPU.

To update: fetch the same files from a newer upstream commit and re-copy.

[Syphon framework]: https://github.com/Syphon/Syphon-Framework
