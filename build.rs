use std::env;

fn main() {
    println!("cargo:rerun-if-changed=native/src");
    println!("cargo:rerun-if-changed=native/include");

    let mut build = cc::Build::new();
    build.cpp(true)
         .flag("-std=c++14")
         .warnings(false) // suppress warnings for cleaner output
         .include("native/include")
         .include("native/src");

    // Handle ONNX Runtime dependency
    if let Ok(ort_root) = env::var("ORT_ROOT") {
         build.include(format!("{}/include", ort_root));
         println!("cargo:rustc-link-search=native={}/lib", ort_root);
    } else if let Ok(ort_dir) = env::var("ONNXRUNTIME_DIR") {
         build.include(format!("{}/include", ort_dir));
         println!("cargo:rustc-link-search=native={}/lib", ort_dir);
    } else {
        // Fallback checks or standard paths
        build.include("/usr/include/onnxruntime");
        println!("cargo:warning=ORT_ROOT or ONNXRUNTIME_DIR not set. Using /usr/include/onnxruntime fallback.");
    }

    build.file("native/src/ten_vad.cc")
         .file("native/src/aed.cc")
         .file("native/src/biquad.cc")
         .file("native/src/fftw.c")
         .file("native/src/fscvrt.cc")
         .file("native/src/pitch_est.cc")
         .file("native/src/stft.cc")
         .compile("ten_vad_static");

    // Link against onnxruntime
    // Note: If using static linking for onnxruntime, this might need adjustment.
    // Usually it's shared.
    println!("cargo:rustc-link-lib=onnxruntime");
}
