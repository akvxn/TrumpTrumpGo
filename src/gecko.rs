// Mode Gecko : TrumpTrumpGo lance Firefox avec un profil dedie, regle pour la vitesse
// et la memoire. Aucune donnee de ton profil Firefox habituel n'est touchee.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Reglages ecrits dans le `user.js` du profil TrumpTrumpGo.
pub const REGLAGES: &[(&str, &str)] = &[
    // --- Interface : style TrumpTrumpGo (userChrome.css), onglets dans la barre de titre ---
    ("toolkit.legacyUserProfileCustomizations.stylesheets", "true"),
    ("browser.tabs.inTitlebar", "1"),
    ("browser.compactmode.show", "true"),
    ("browser.toolbars.bookmarks.visibility", "\"never\""),
    // --- Memoire : moins de processus, onglets inactifs dechargeables ---
    ("dom.ipc.processCount", "4"),
    ("browser.tabs.unloadOnLowMemory", "true"),
    ("browser.sessionhistory.max_total_viewers", "2"),
    ("browser.cache.memory.capacity", "49152"),
    ("image.mem.max_decoded_image_kb", "51200"),
    ("browser.sessionstore.interval", "60000"),
    ("browser.sessionstore.max_tabs_undo", "3"),
    ("dom.ipc.processPrelaunch.enabled", "false"),
    ("dom.ipc.keepProcessesAlive.web", "0"),
    ("browser.preferences.defaultPerformanceSettings.enabled", "false"),
    ("browser.urlbar.quicksuggest.enabled", "false"),
    ("browser.discovery.enabled", "false"),
    ("browser.tabs.firefox-view", "false"),
    ("browser.translations.enable", "false"),
    ("extensions.formautofill.creditCards.enabled", "false"),
    // --- Vitesse : pas d'animations, demarrage allege ---
    ("browser.tabs.animate", "false"),
    ("browser.fullscreen.animate", "false"),
    ("toolkit.cosmeticAnimations.enabled", "false"),
    ("browser.newtabpage.enabled", "false"),
    ("browser.startup.homepage", "\"https://duckduckgo.com/\""),
    ("browser.shell.checkDefaultBrowser", "false"),
    // --- Confidentialite : pas de telemetrie, pas de contenu sponsorise ---
    ("datareporting.healthreport.uploadEnabled", "false"),
    ("datareporting.policy.dataSubmissionEnabled", "false"),
    ("toolkit.telemetry.enabled", "false"),
    ("toolkit.telemetry.unified", "false"),
    ("browser.newtabpage.activity-stream.showSponsored", "false"),
    ("browser.newtabpage.activity-stream.showSponsoredTopSites", "false"),
    ("extensions.pocket.enabled", "false"),
    ("privacy.trackingprotection.enabled", "true"),
    ("browser.contentblocking.category", "\"strict\""),
];

pub fn contenu_user_js() -> String {
    let mut texte = String::from("// Genere par TrumpTrumpGo a chaque lancement : ne pas modifier.\n");
    for (nom, valeur) in REGLAGES {
        texte.push_str(&format!("user_pref(\"{nom}\", {valeur});\n"));
    }
    texte
}

/// Cherche firefox.exe aux emplacements d'installation habituels.
pub fn trouver_firefox() -> Option<PathBuf> {
    ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
        .iter()
        .filter_map(|variable| std::env::var_os(variable))
        .map(|base| PathBuf::from(base).join("Mozilla Firefox").join("firefox.exe"))
        .find(|chemin| chemin.is_file())
}

/// Style de l'interface (onglets, barre d'adresse) appliqué à Firefox.
pub const STYLE: &str = include_str!("firefox.css");

pub fn preparer_profil(profil: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(profil.join("chrome"))?;
    std::fs::write(profil.join("chrome").join("userChrome.css"), STYLE)?;
    std::fs::write(profil.join("user.js"), contenu_user_js())
}

pub fn lancer(profil: &Path) -> Result<(), String> {
    let firefox = trouver_firefox().ok_or("Firefox est introuvable. Installe-le depuis mozilla.org.")?;
    preparer_profil(profil).map_err(|e| format!("Profil impossible a preparer : {e}"))?;
    Command::new(firefox)
        .arg("-no-remote")
        .arg("-profile")
        .arg(profil)
        .spawn()
        .map_err(|e| format!("Lancement impossible : {e}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_js_contient_les_reglages_memoire() {
        let texte = contenu_user_js();
        assert!(texte.contains("user_pref(\"dom.ipc.processCount\", 4);"));
        assert!(texte.contains("user_pref(\"browser.startup.homepage\", \"https://duckduckgo.com/\");"));
    }

    #[test]
    fn profil_ecrit_dans_le_dossier_donne() {
        let dossier = std::env::temp_dir().join("trumptrumpgo-test-gecko");
        let _ = std::fs::remove_dir_all(&dossier);
        preparer_profil(&dossier).unwrap();
        assert!(dossier.join("user.js").is_file());
        assert!(dossier.join("chrome").join("userChrome.css").is_file());
        let _ = std::fs::remove_dir_all(&dossier);
    }
}
