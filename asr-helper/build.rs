fn main() {
    println!("cargo:rerun-if-changed=src/audio.c");
    println!("cargo:rerun-if-changed=vendor/miniaudio/miniaudio.h");
    cc::Build::new()
        .file("src/audio.c")
        .include("vendor/miniaudio")
        .warnings(false)
        .opt_level(2)
        .compile("vena_audio");
    match std::env::var("CARGO_CFG_TARGET_OS").as_deref() {
        Ok("linux") => {
            for lib in ["dl", "pthread", "m"] {
                println!("cargo:rustc-link-lib={lib}");
            }
        }
        Ok("macos") => {
            for framework in ["CoreAudio", "AudioToolbox", "CoreFoundation", "AudioUnit"] {
                println!("cargo:rustc-link-lib=framework={framework}");
            }
        }
        _ => panic!("vena-asr supports Linux and macOS"),
    }
}
