fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icone.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        // Le chargeur WebView2 utilise des fonctions d'advapi32 (EventRegister, etc.)
        // qui ne sont pas toujours liees automatiquement dans la version optimisee.
        println!("cargo:rustc-link-lib=advapi32");

        // Icone et nom affiche par Windows (explorateur, gestionnaire des taches).
        let mut ressources = winresource::WindowsResource::new();
        ressources
            .set_icon("assets/icone.ico")
            .set("ProductName", "TrumpTrumpGo")
            .set("FileDescription", "TrumpTrumpGo")
            .set("OriginalFilename", "TrumpTrumpGo.exe");
        ressources.compile().expect("ressources Windows");
    }
}
