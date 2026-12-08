fn main() {
    tauri_build::build();

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    // macOS: the GL output path creates/manages its own NSWindow via raw `msg_send!`
    // (engine/output_engine/macos_window.rs), so AppKit must be linked. Foundation is
    // pulled in transitively by objc2-foundation. The Audio Unit host
    // (engine/audio_unit.rs) drives the public AudioUnit C API, which lives in
    // AudioUnit/AudioToolbox; CFString handling needs CoreFoundation. The Syphon
    // host (engine/syphon.rs) wraps textures in IOSurfaces via CGL.
    if target_os == "macos" {
        println!("cargo::rustc-link-lib=framework=AppKit");
        println!("cargo::rustc-link-lib=framework=AudioUnit");
        println!("cargo::rustc-link-lib=framework=AudioToolbox");
        println!("cargo::rustc-link-lib=framework=CoreAudio");
        println!("cargo::rustc-link-lib=framework=CoreFoundation");
        println!("cargo::rustc-link-lib=framework=CoreVideo");
        println!("cargo::rustc-link-lib=framework=CoreGraphics");
        println!("cargo::rustc-link-lib=framework=IOSurface");
        println!("cargo::rustc-link-lib=framework=OpenGL");

        // Vendored Syphon framework core (BSD-style license, vendor/syphon/License.txt).
        // Only the GL/Metal-free server/client/directory core is compiled; the shim
        // lala_syphon.m exposes it to Rust as plain C functions. The build script's
        // cwd is src-tauri, so the vendor dir is one level up.
        let syphon = std::path::Path::new("../vendor/syphon");
        if syphon.join("SyphonServerBase.m").exists() {
            // The cc crate passes ar's deterministic flag "D", which this
            // Xcode's BSD ar rejects — wrap ar to strip it.
            let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
            let wrapper = out_dir.join("ar-nod.sh");
            std::fs::write(&wrapper, "#!/bin/sh\nout=\"\"\nfor a in \"$@\"; do\n  case \"$a\" in\n    -*) out=\"$out $(printf '%s' \"$a\" | tr -d 'D')\" ;;\n    *) out=\"$out $a\" ;;\n  esac\ndone\nexec ar $out\n").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).unwrap();
            }
            std::env::set_var("AR", &wrapper);

            let mut build = cc::Build::new();
            build
                .include(syphon)
                .files([
                    "SyphonServerBase.m",
                    "SyphonServerDirectory.m",
                    "SyphonServerConnectionManager.m",
                    "SyphonClientBase.m",
                    "SyphonClientConnectionManager.m",
                    "SyphonCFMessageSender.m",
                    "SyphonCFMessageReceiver.m",
                    "SyphonMessageSender.m",
                    "SyphonMessageReceiver.m",
                    "SyphonMessageQueue.m",
                    "SyphonMessaging.m",
                    "SyphonPrivate.m",
                    "lala_syphon.m",
                ].iter().map(|f| syphon.join(f)))
                .file(syphon.join("SyphonDispatch.c"))
                .flag("-fobjc-arc")
                .flag("-Wno-deprecated-declarations")
                .flag("-Wno-unguarded-availability-new")
                .flag("-Wno-unused-parameter")
                .flag("-include")
                .flag(syphon.join("lala_prefix.h").to_str().unwrap());
            build.compile("lalasyphon");
            println!("cargo:rerun-if-changed=vendor/syphon");
        } else {
            println!("cargo:warning=vendor/syphon not found — native Syphon I/O disabled");
        }
    }

    // Copy libmpv-2.dll next to the compiled binary so it can be loaded at runtime.
    // OUT_DIR is  target/{profile}/build/inkue-<hash>/out  — three levels up is target/{profile}.
    #[cfg(target_os = "windows")]
    {
        let out_dir = std::env::var("OUT_DIR").unwrap();
        let target_dir = std::path::Path::new(&out_dir)
            .ancestors()
            .nth(3)
            .unwrap()
            .to_path_buf();

        let dll_src = std::path::Path::new("vendor/mpv/libmpv-2.dll");
        let dll_dst = target_dir.join("libmpv-2.dll");

        if dll_src.exists() {
            if let Err(e) = std::fs::copy(dll_src, &dll_dst) {
                // The destination is locked while the app is running (`tauri dev`
                // holds libmpv-2.dll open). If a copy is already in place, keep going
                // rather than failing the whole build; otherwise it's a real error.
                if dll_dst.exists() {
                    println!("cargo:warning=libmpv-2.dll in use — keeping existing copy ({e})");
                } else {
                    panic!("Failed to copy vendor/mpv/libmpv-2.dll to target dir: {e}");
                }
            }
            println!("cargo:rerun-if-changed=vendor/mpv/libmpv-2.dll");
        } else {
            println!("cargo:warning=vendor/mpv/libmpv-2.dll not found — video playback will fail at runtime");
        }
    }
}
