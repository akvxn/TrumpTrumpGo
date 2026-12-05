fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    // Le chargeur WebView2 utilise des fonctions d'advapi32 (EventRegister, etc.)
    // qui ne sont pas toujours liees automatiquement dans la version optimisee.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-link-lib=advapi32");
    }
}
