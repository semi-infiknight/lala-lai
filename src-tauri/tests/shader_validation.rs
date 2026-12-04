//! Offline GLSL validation for the compositor shaders. When `glslangValidator`
//! is on PATH (e.g. the `glslang-tools` package), the fully composed composite
//! shader (composite.frag with GLSL_BLEND_FN substituted) and warp.frag are
//! compiled and linked. Without the binary the test skips cleanly.

use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

fn glslang() -> Option<PathBuf> {
    let candidate = PathBuf::from("glslangValidator");
    if Command::new(&candidate).arg("--version").output().is_ok() {
        return Some(candidate);
    }
    for dir in ["/usr/bin", "/usr/local/bin"] {
        let p = PathBuf::from(dir).join("glslangValidator");
        if p.exists() {
            return Some(p);
        }
    }
    None
}

const VERT: &str = r#"#version 150 core
in vec2 a_pos;
out vec2 v_uv;
void main() { v_uv = a_pos * 0.5 + 0.5; gl_Position = vec4(a_pos, 0.0, 1.0); }
"#;

#[test]
fn composite_and_warp_shaders_compile_and_link() {
    let Some(tool) = glslang() else {
        eprintln!("glslangValidator not installed; skipping shader validation");
        return;
    };
    let dir = std::env::temp_dir().join(format!("lala-lai-shaders-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();

    let frag = include_str!("../src/engine/output_engine/composite.frag");
    let blend = lala_lai_lib::engine::output_engine::blend::GLSL_BLEND_FN;
    let composed = frag.replace("/*__BLEND_FUNCTIONS__*/", blend);
    assert!(!composed.contains("__BLEND_FUNCTIONS__"), "blend functions not substituted");
    // Every blend-mode id must be handled by the shader.
    for mode in lala_lai_lib::engine::output_engine::blend::BlendMode::ALL {
        assert!(
            composed.contains(&format!("mode == {}", mode.shader_id())),
            "shader missing blend mode {:?}",
            mode
        );
    }

    let vert = dir.join("quad.vert");
    let composite = dir.join("composite.frag");
    let warp = dir.join("warp.frag");
    std::fs::write(&vert, VERT).unwrap();
    std::fs::write(&composite, composed).unwrap();
    std::fs::write(&warp, include_str!("../src/engine/output_engine/warp.frag")).unwrap();

    for frag_file in [&composite, &warp] {
        let out = Command::new(&tool)
            .arg("-l")
            .arg(&vert)
            .arg(frag_file)
            .output()
            .expect("glslangValidator failed to run");
        assert!(
            out.status.success(),
            "shader {:?} failed validation:\n{}",
            frag_file,
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
    let _ = std::io::stdout().flush();
}
