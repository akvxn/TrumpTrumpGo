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
    ("dom.ipc.processCount", "2"),
    ("dom.ipc.processCount.webIsolated", "2"),
    ("memory.free_dirty_pages", "true"),
    ("media.memory_cache_max_size", "16384"),
    ("browser.sessionhistory.max_entries", "20"),
    ("browser.tabs.unloadOnLowMemory", "true"),
    ("browser.sessionhistory.max_total_viewers", "0"),
    ("browser.cache.memory.capacity", "16384"),
    ("image.mem.max_decoded_image_kb", "20480"),
    ("browser.sessionstore.interval", "60000"),
    ("browser.sessionstore.max_tabs_undo", "3"),
    ("dom.ipc.processPrelaunch.enabled", "false"),
    ("dom.ipc.keepProcessesAlive.web", "0"),
    ("browser.preferences.defaultPerformanceSettings.enabled", "false"),
    ("browser.urlbar.quicksuggest.enabled", "false"),
    ("browser.sessionstore.resume_from_crash", "false"),
    ("browser.shell.checkDefaultBrowser", "false"),
    ("browser.discovery.enabled", "false"),
    ("browser.tabs.firefox-view", "false"),
    ("browser.translations.enable", "false"),
    ("extensions.formautofill.creditCards.enabled", "false"),
    // --- Vitesse : pas d'animations, demarrage allege ---
    ("browser.tabs.animate", "false"),
    ("browser.fullscreen.animate", "false"),
    ("toolkit.cosmeticAnimations.enabled", "false"),
    ("browser.newtabpage.enabled", "false"),
    ("browser.startup.homepage", "\"https://duckduckgo.com/?kak=-1&kax=-1&kaq=-1&kap=-1&kao=-1&kau=-1\""),
    ("browser.shell.checkDefaultBrowser", "false"),
    ("browser.aboutwelcome.enabled", "false"),
    ("network.connectivity-service.enabled", "false"),
    ("app.shield.optoutstudies.enabled", "false"),
    ("extensions.getAddons.showPane", "false"),
    ("extensions.htmlaboutaddons.recommendations.enabled", "false"),
    ("browser.contentblocking.report.monitor.enabled", "false"),
    ("browser.contentblocking.report.lockwise.enabled", "false"),
    ("browser.contentblocking.report.vpn.enabled", "false"),
    ("browser.contentblocking.report.hide_vpn_banner", "true"),
    ("browser.privatebrowsing.vpnpromourl", "\"\""),
    ("browser.preferences.moreFromMozilla", "false"),
    ("browser.newtabpage.activity-stream.feeds.snippets", "false"),
    ("browser.newtabpage.activity-stream.feeds.section.topstories", "false"),
    ("browser.newtabpage.activity-stream.showSponsoredCheckboxes", "false"),
    ("toolkit.telemetry.server", "\"\""),
    ("toolkit.telemetry.archive.enabled", "false"),
    ("toolkit.telemetry.newProfilePing.enabled", "false"),
    ("toolkit.telemetry.shutdownPingSender.enabled", "false"),
    ("toolkit.telemetry.updatePing.enabled", "false"),
    ("toolkit.telemetry.bhrPing.enabled", "false"),
    ("toolkit.telemetry.firstShutdownPing.enabled", "false"),
    ("browser.send_pings", "false"),
    ("app.feedback.baseURL", "\"\""),
    ("browser.helperApps.deleteTempFileOnExit", "true"),
    // --- Pas de compte Mozilla, pas de synchronisation ni de services Mozilla en arrière-plan ---
    ("identity.fxaccounts.enabled", "false"),
    ("identity.fxaccounts.toolbar.enabled", "false"),
    ("identity.fxaccounts.pairing.enabled", "false"),
    ("services.sync.engine.addons", "false"),
    ("network.captive-portal-service.enabled", "false"),
    ("browser.region.update.enabled", "false"),
    ("browser.newtabpage.activity-stream.feeds.telemetry", "false"),
    ("browser.ping-centre.telemetry", "false"),
    ("browser.urlbar.suggest.quicksuggest.sponsored", "false"),
    ("browser.urlbar.suggest.quicksuggest.nonsponsored", "false"),
    ("browser.promo.focus.enabled", "false"),
    ("browser.newtabpage.activity-stream.asrouter.providers.onboarding", "\"\""),
    ("browser.newtabpage.activity-stream.asrouter.providers.message-groups", "\"\""),
    ("browser.newtabpage.activity-stream.asrouter.providers.messaging-experiments", "\"\""),
    ("browser.newtabpage.activity-stream.asrouter.providers.snippets", "\"\""),
    ("browser.newtabpage.activity-stream.asrouter.providers.whats-new-panel", "\"\""),
    ("browser.newtabpage.activity-stream.asrouter.userprefs.cfr.addons", "false"),
    ("browser.newtabpage.activity-stream.asrouter.userprefs.cfr.features", "false"),
    ("browser.shell.didSkipDefaultBrowserCheckOnFirstRun", "true"),
    ("browser.defaultbrowser.notificationbar", "false"),
    ("browser.promo.pin.enabled", "false"),
    ("browser.startup.upgradeDialog.enabled", "false"),
    ("browser.startup.firstrunSkipsHomepage", "true"),
    ("startup.homepage_override_url", "\"\""),
    ("app.normandy.enabled", "false"),
    ("messaging-system.rsexperimentloader.enabled", "false"),
    ("browser.newtabpage.activity-stream.asrouter.providers.cfr", "\"\""),
    ("browser.vpn_promo.enabled", "false"),
    ("termsofuse.bypassNotification", "true"),
    ("browser.preonboarding.enabled", "false"),
    ("trailhead.firstrun.didSeeAboutWelcome", "true"),
    ("startup.homepage_welcome_url", "\"\""),
    ("startup.homepage_welcome_url.additional", "\"\""),
    ("browser.startup.homepage_override.mstone", "\"ignore\""),
    ("app.update.auto", "false"),
    ("app.update.enabled", "false"),
    ("app.update.service.enabled", "false"),
    ("browser.shell.skipDefaultBrowserCheckOnFirstRun", "true"),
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
    let usuel = ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "LOCALAPPDATA"]
        .iter()
        .filter_map(|variable| std::env::var_os(variable))
        .map(|base| PathBuf::from(base).join("Mozilla Firefox").join("firefox.exe"))
        .find(|chemin| chemin.is_file());
    usuel.or_else(chemin_registre)
}

/// Emplacement de Firefox déclaré dans le registre (installation dans un autre dossier ou un autre disque).
fn chemin_registre() -> Option<PathBuf> {
    ["HKLM", "HKCU"].iter().find_map(|ruche| {
        let mut commande = Command::new("reg.exe");
        commande.args(["query", &format!(r"{ruche}\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths\firefox.exe"), "/ve"]);
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut commande, 0x0800_0000);
        let sortie = String::from_utf8_lossy(&commande.output().ok()?.stdout).to_string();
        let valeur = sortie.lines().find(|l| l.contains("REG_SZ"))?.split("REG_SZ").nth(1)?.trim().trim_matches('"').to_string();
        let chemin = PathBuf::from(valeur);
        chemin.is_file().then_some(chemin)
    })
}

/// Le moteur Gecko demande Firefox installé : sans lui, TrumpTrumpGo utilise son navigateur intégré (WebView2).
pub fn disponible() -> bool {
    trouver_firefox().is_some()
}

/// Mis à `true` quand le lancement de Gecko échoue : le son n'attend plus une fenêtre qui ne viendra pas.
static ABANDON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Style de l'interface (onglets, barre d'adresse) appliqué à Firefox.
pub const STYLE: &str = include_str!("firefox.css");
pub const STYLE_CONTENU: &str = include_str!("firefox-contenu.css");

pub fn preparer_profil(profil: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(profil.join("chrome"))?;
    std::fs::write(profil.join("chrome").join("userChrome.css"), STYLE)?;
    std::fs::write(profil.join("chrome").join("userContent.css"), STYLE_CONTENU)?;
    std::fs::write(profil.join("user.js"), contenu_user_js())
}

/// Change quand la façon de renommer le moteur change : force une nouvelle copie.
const REVISION_MARQUE: &str = "10";
const NOM_MOTEUR: &str = "TrumpTrumpGo-moteur.exe";
const MARQUE: &str = "TrumpTrumpGo";
/// Fichiers de la copie qui permettraient au moteur de se modifier ou de se déclarer navigateur par défaut.
const A_ECARTER: &[&str] = &[
    "maintenanceservice.exe", "maintenanceservice_installer.exe", "default-browser-agent.exe",
    "updater.exe", "uninstall", "install.log", "installation_telemetry.json", "firefox.exe.sig",
    "firefox.VisualElementsManifest.xml", "VisualElements", "confused_fox.pdf",
];

fn version_firefox(dossier: &Path) -> Option<String> {
    let texte = std::fs::read_to_string(dossier.join("application.ini")).ok()?;
    texte.lines().find_map(|ligne| ligne.strip_prefix("Version=").map(|v| v.trim().to_string()))
}

fn copier_dossier(source: &Path, cible: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(cible)?;
    for entree in std::fs::read_dir(source)? {
        let entree = entree?;
        let nom = entree.file_name();
        if A_ECARTER.iter().any(|a| nom.to_string_lossy().eq_ignore_ascii_case(a)) {
            continue;
        }
        let destination = cible.join(&nom);
        if entree.file_type()?.is_dir() {
            copier_dossier(&entree.path(), &destination)?;
        } else {
            std::fs::copy(entree.path(), destination)?;
        }
    }
    Ok(())
}

/// Réécrit `omni.ja` en changeant les fichiers de marque (nom affiché dans les fenêtres et les menus).
fn renommer_omni(omni: &Path, avec_police: bool) -> Result<(), String> {
    // omni.ja a une disposition particulière que .NET lit sans problème (PowerShell est présent sur Windows).
    const SCRIPT: &str = r##"
Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
$z = [IO.Compression.ZipFile]::Open($env:TTG_OMNI, 'Update')
foreach ($e in @($z.Entries | Where-Object { $_.FullName -match 'branding/brand\.(ftl|properties)$' })) {
  $nom = $e.FullName
  $r = New-Object IO.StreamReader($e.Open()); $texte = $r.ReadToEnd(); $r.Close()
  $e.Delete()
  $w = New-Object IO.StreamWriter(($z.CreateEntry($nom)).Open(), (New-Object Text.UTF8Encoding($false)))
  $w.Write(($texte -replace 'Mozilla Firefox', $env:TTG_MARQUE -replace 'Firefox', $env:TTG_MARQUE)); $w.Close()
}
Add-Type -AssemblyName System.Drawing
$icone = [Drawing.Image]::FromFile($env:TTG_ICONE)
$b64 = [Convert]::ToBase64String([IO.File]::ReadAllBytes($env:TTG_ICONE))
$svgLogo = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256" width="256" height="256"><image width="256" height="256" href="data:image/png;base64,' + $b64 + '"/></svg>'
$svgTexte = '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 64" width="400" height="64"><text x="0" y="48" font-family="Segoe UI, sans-serif" font-size="46" font-weight="700" fill="#ee6a2c">' + $env:TTG_MARQUE + '</text></svg>'
$motif = '(^|/)([^/]*(fox|wordmark|about-logo|splash-logo|focus-logo)[^/]*|icon(16|32|48|64|128)|about)\.(png|svg)$'
foreach ($e in @($z.Entries | Where-Object { $_.FullName -match $motif -and $_.FullName -notmatch 'cc-logo|x-logo' })) {
  $nom = $e.FullName
  if ($nom -match '\.png$') {
    $ms = New-Object IO.MemoryStream; $s = $e.Open(); $s.CopyTo($ms); $s.Close()
    $orig = [Drawing.Image]::FromStream($ms); $l = $orig.Width; $h = $orig.Height; $orig.Dispose()
    $bmp = New-Object Drawing.Bitmap($l, $h); $g = [Drawing.Graphics]::FromImage($bmp)
    $g.InterpolationMode = 'HighQualityBicubic'; $g.DrawImage($icone, 0, 0, $l, $h); $g.Dispose()
    $sortie = New-Object IO.MemoryStream; $bmp.Save($sortie, [Drawing.Imaging.ImageFormat]::Png); $bmp.Dispose()
    $octets = $sortie.ToArray()
  } else {
    $texte = if ($nom -match 'wordmark') { $svgTexte } else { $svgLogo }
    $octets = [Text.Encoding]::UTF8.GetBytes($texte)
  }
  $e.Delete()
  $w = ($z.CreateEntry($nom)).Open(); $w.Write($octets, 0, $octets.Length); $w.Close()
}$police = [IO.File]::ReadAllBytes($env:TTG_POLICE)
if ($env:TTG_AVEC_POLICE -eq '1') { $s = ($z.CreateEntry('chrome/browser/content/browser/fonts/InterVariable.woff2')).Open(); $s.Write($police, 0, $police.Length); $s.Close() }
$utf8 = New-Object Text.UTF8Encoding($false)
foreach ($e in @($z.Entries | Where-Object { $_.FullName -match '(localization|locale)/(fr|en-US)/.*\.(ftl|properties|dtd)$' })) {
  $r = New-Object IO.StreamReader($e.Open()); $texte = $r.ReadToEnd(); $r.Close()
  if ($texte -notmatch 'Firefox|Mozilla') { continue }
  $nom = $e.FullName; $e.Delete()
  $w = New-Object IO.StreamWriter(($z.CreateEntry($nom)).Open(), $utf8); $w.Write($texte.Replace('Firefox', $env:TTG_MARQUE).Replace('Mozilla', $env:TTG_MARQUE)); $w.Close()
}$z.Dispose()
"##;
    let icone = omni.with_extension("logo.png");
    std::fs::write(&icone, include_bytes!("../assets/icone.png")).map_err(|e| format!("Rebrand impossible : {e}"))?;
    let police = omni.with_extension("police.woff2");
    std::fs::write(&police, include_bytes!("../assets/police/InterVariable.woff2")).map_err(|e| format!("Rebrand impossible : {e}"))?;
    let mut commande = Command::new("powershell.exe");
    commande
        .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
        .env("TTG_OMNI", omni)
        .env("TTG_MARQUE", MARQUE)
        .env("TTG_ICONE", &icone)
        .env("TTG_POLICE", &police)
        .env("TTG_AVEC_POLICE", if avec_police { "1" } else { "0" });
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut commande, 0x0800_0000); // sans fenêtre
    let sortie = commande.output().map_err(|e| format!("Rebrand impossible : {e}"));
    let _ = std::fs::remove_file(&icone);
    let _ = std::fs::remove_file(&police);
    let sortie = sortie?;
    if sortie.status.success() {
        Ok(())
    } else {
        Err(format!("Rebrand impossible : {}", String::from_utf8_lossy(&sortie.stderr)))
    }
}
/// Active le script de démarrage qui ajoute les thèmes Clair / Sombre / Noir et leur bouton.
fn installer_themes(moteur: &Path) -> std::io::Result<()> {
    let prefs = moteur.join("defaults").join("pref");
    std::fs::create_dir_all(&prefs)?;
    std::fs::write(
        prefs.join("autoconfig.js"),
        "pref(\"general.config.filename\", \"ttg.cfg\");\npref(\"general.config.obscure_value\", 0);\npref(\"general.config.sandbox_enabled\", false);\n",
    )?;
    // Moteur de recherche : DuckDuckGo partout (barre d'adresse, nouvel onglet), plus de Google ni de Bing.
    let distribution = moteur.join("distribution");
    std::fs::create_dir_all(&distribution)?;
    std::fs::write(distribution.join("policies.json"), POLITIQUES)?;
    // La première ligne d'un fichier .cfg est ignorée par Firefox.
    std::fs::write(moteur.join("ttg.cfg"), format!("// TrumpTrumpGo\n{}", include_str!("autoconfig.js")))
}

const POLITIQUES: &str = r#"{
  "policies": {
    "SearchEngines": {
      "Default": "DuckDuckGo",
      "Remove": ["Google", "Bing", "Amazon.fr", "Amazon.com", "eBay", "Wikipedia (fr)", "Wikipedia (en)"]
    },
    "DontCheckDefaultBrowser": true,
    "DisableTelemetry": true,
    "DisableFirefoxStudies": true,
    "DisableFeedbackCommands": true,
    "DisableFirefoxAccounts": true,
    "NoDefaultBookmarks": true,
    "OverrideFirstRunPage": "",
    "OverridePostUpdatePage": ""
  }
}
"#;

/// Prépare (une seule fois par version de Firefox) une copie privée du moteur sous le nom TrumpTrumpGo.
/// La copie se fait dans un dossier à part, puis est renommée d'un coup : un moteur déjà ouvert ne gêne jamais.
fn installer_moteur(racine: &Path, profil: &Path) -> Result<PathBuf, String> {
    let source = trouver_firefox()
        .and_then(|exe| exe.parent().map(Path::to_path_buf))
        .ok_or("Firefox est introuvable. Installe-le depuis mozilla.org.")?;
    let nom = format!("Moteur-{}-{REVISION_MARQUE}", version_firefox(&source).unwrap_or_default());
    let moteur = racine.join(&nom);
    let exe = moteur.join(NOM_MOTEUR);
    if exe.is_file() && moteur.join(".ttg-ok").is_file() {
        nettoyer_anciens(racine, &nom);
        return Ok(exe);
    }
    let echec = |e: std::io::Error| format!("Copie du moteur impossible : {e}");
    let provisoire = racine.join(format!("{nom}.tmp"));
    let _ = std::fs::remove_dir_all(&provisoire);
    copier_dossier(&source, &provisoire).map_err(echec)?;
    let exe_provisoire = provisoire.join(NOM_MOTEUR);
    std::fs::rename(provisoire.join("firefox.exe"), &exe_provisoire).map_err(echec)?;
    renommer_omni(&provisoire.join("browser").join("omni.ja"), true)?;
    renommer_omni(&provisoire.join("omni.ja"), false)?;
    installer_themes(&provisoire).map_err(echec)?;
    crate::ressources::copier_identite(&exe_provisoire)?;
    std::fs::write(provisoire.join(".ttg-ok"), &nom).map_err(echec)?;
    let _ = std::fs::remove_dir_all(&moteur);
    std::fs::rename(&provisoire, &moteur).map_err(echec)?;
    // Le cache de démarrage contient l'ancienne interface.
    let _ = std::fs::remove_dir_all(profil.join("startupCache"));
    nettoyer_anciens(racine, &nom);
    Ok(exe)
}

/// Supprime les anciennes copies du moteur (celles encore ouvertes sont laissées, on réessaiera).
fn nettoyer_anciens(racine: &Path, garder: &str) {
    if let Ok(entrees) = std::fs::read_dir(racine) {
        for entree in entrees.flatten() {
            let nom = entree.file_name().to_string_lossy().to_string();
            if nom.starts_with("Moteur") && nom != garder {
                let _ = std::fs::remove_dir_all(entree.path());
            }
        }
    }
}
#[cfg(windows)]
mod fenetres {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetSystemMetrics, GetWindowThreadProcessId, LoadImageW, SendMessageW,
        ICON_BIG, ICON_SMALL, IMAGE_ICON, SM_CXICON, SM_CXSMICON, WM_SETICON,
    };

    struct Contexte { pids: Vec<u32>, grande: isize, petite: isize }

    unsafe extern "system" fn appliquer(fenetre: HWND, parametre: LPARAM) -> BOOL {
        let contexte = &*(parametre as *const Contexte);
        let mut pid = 0;
        GetWindowThreadProcessId(fenetre, &mut pid);
        if contexte.pids.contains(&pid) {
            SendMessageW(fenetre, WM_SETICON, ICON_BIG as usize, contexte.grande);
            SendMessageW(fenetre, WM_SETICON, ICON_SMALL as usize, contexte.petite);
        }
        1
    }

    /// Met l'icône TrumpTrumpGo (celle de cet exécutable) sur les fenêtres du moteur.
    pub fn mettre_icone(pids: Vec<u32>) {
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let charger = |taille: i32| LoadImageW(module, 1 as *const u16, IMAGE_ICON, taille, taille, 0) as isize;
            let contexte = Contexte {
                pids,
                grande: charger(GetSystemMetrics(SM_CXICON)),
                petite: charger(GetSystemMetrics(SM_CXSMICON)),
            };
            if contexte.grande != 0 {
                EnumWindows(Some(appliquer), &contexte as *const Contexte as LPARAM);
            }
        }
    }

    /// Numéros des processus dont l'exécutable porte ce nom.
    pub fn pids_moteur(nom: &str) -> Vec<u32> {
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
        };
        let mut pids = Vec::new();
        unsafe {
            let instantane = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            let mut entree: PROCESSENTRY32W = std::mem::zeroed();
            entree.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            let mut suite = Process32FirstW(instantane, &mut entree);
            while suite != 0 {
                let longueur = entree.szExeFile.iter().position(|&c| c == 0).unwrap_or(0);
                if String::from_utf16_lossy(&entree.szExeFile[..longueur]).eq_ignore_ascii_case(nom) {
                    pids.push(entree.th32ProcessID);
                }
                suite = Process32NextW(instantane, &mut entree);
            }
            windows_sys::Win32::Foundation::CloseHandle(instantane);
        }
        pids
    }

    unsafe extern "system" fn chercher_visible(fenetre: HWND, parametre: LPARAM) -> BOOL {
        use windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible;
        let contexte = &mut *(parametre as *mut (Vec<u32>, bool));
        let mut pid = 0;
        GetWindowThreadProcessId(fenetre, &mut pid);
        if contexte.0.contains(&pid) && IsWindowVisible(fenetre) != 0 {
            contexte.1 = true;
            return 0;
        }
        1
    }

    /// Vrai quand une fenêtre visible du moteur existe : le lancement est terminé.
    fn fenetre_moteur_visible() -> bool {
        let mut contexte = (pids_moteur(super::NOM_MOTEUR), false);
        if !contexte.0.is_empty() {
            unsafe { EnumWindows(Some(chercher_visible), &mut contexte as *mut (Vec<u32>, bool) as LPARAM) };
        }
        contexte.1
    }

    /// Joue le son une seule fois, sur la sortie par défaut de Windows, quand la fenêtre du navigateur est affichée.
    /// Avec `attendre_moteur` faux (ancien mode), joue juste après un court délai. Le journal est dans `son.txt`.
    pub fn jouer(source: super::SonSource, journal_chemin: std::path::PathBuf, attendre_moteur: bool) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || {
            let debut = std::time::Instant::now();
            let mut journal = String::new();
            let mut noter = |ligne: String| {
                journal.push_str(&format!("[{:>5} ms] {ligne}\n", debut.elapsed().as_millis()));
                let _ = std::fs::write(&journal_chemin, &journal);
            };
            if attendre_moteur {
                // Moteur déjà ouvert : c'est une nouvelle fenêtre, pas un lancement, donc pas de son.
                if !pids_moteur(super::NOM_MOTEUR).is_empty() {
                    noter("moteur deja ouvert : pas de son".into());
                    return;
                }
                noter("attente de la fenetre du navigateur".into());
                let limite = std::time::Instant::now() + std::time::Duration::from_secs(90);
                while !fenetre_moteur_visible() && std::time::Instant::now() < limite {
                    if super::ABANDON.load(std::sync::atomic::Ordering::Relaxed) {
                        noter("lancement de Gecko abandonne : pas de son ici".into());
                        return;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                noter("fenetre affichee".into());
            }
            // Un casque ou une enceinte qui se réveille avale le début du son.
            std::thread::sleep(std::time::Duration::from_millis(700));
            match decoder_mp3(source) {
                Err(e) => noter(format!("decodage impossible : {e}")),
                Ok((canaux, frequence, pcm)) => {
                    noter(format!("decode : {canaux} canaux, {frequence} Hz, {} echantillons", pcm.len()));
                    match lire_pcm(canaux, frequence, &pcm) {
                        Ok(()) => noter("lecture terminee".into()),
                        Err(e) => noter(format!("lecture impossible : {e}")),
                    }
                }
            }
        })
    }
    /// Décode un mp3 en PCM 16 bits entrelacé : (canaux, fréquence, échantillons).
    fn decoder_mp3(source: super::SonSource) -> Result<(u16, u32, Vec<i16>), String> {
        use symphonia::core::{audio::SampleBuffer, codecs::DecoderOptions, formats::FormatOptions, io::MediaSourceStream, meta::MetadataOptions, probe::Hint};
        let octets = match source {
            super::SonSource::Fichier(chemin) => std::fs::read(chemin).map_err(|e| e.to_string())?,
            super::SonSource::Integre => super::SON_INTEGRE.to_vec(),
        };
        let flux = MediaSourceStream::new(Box::new(std::io::Cursor::new(octets)), Default::default());
        let mut indice = Hint::new();
        indice.with_extension("mp3");
        let sonde = symphonia::default::get_probe()
            .format(&indice, flux, &FormatOptions::default(), &MetadataOptions::default())
            .map_err(|e| e.to_string())?;
        let mut format = sonde.format;
        let piste = format.default_track().ok_or("aucune piste audio")?;
        let id = piste.id;
        let mut decodeur = symphonia::default::get_codecs()
            .make(&piste.codec_params, &DecoderOptions::default())
            .map_err(|e| e.to_string())?;
        let (mut canaux, mut frequence, mut pcm) = (2u16, 44100u32, Vec::new());
        while let Ok(paquet) = format.next_packet() {
            if paquet.track_id() != id {
                continue;
            }
            if let Ok(tampon) = decodeur.decode(&paquet) {
                let spec = *tampon.spec();
                canaux = spec.channels.count() as u16;
                frequence = spec.rate;
                let mut echantillons = SampleBuffer::<i16>::new(tampon.capacity() as u64, spec);
                echantillons.copy_interleaved_ref(tampon);
                pcm.extend_from_slice(echantillons.samples());
            }
        }
        if pcm.is_empty() {
            return Err("fichier vide".into());
        }
        Ok((canaux, frequence, pcm))
    }

    /// Joue le PCM sur la sortie par défaut de Windows (waveOut) et attend la fin, 15 secondes au plus.
    fn lire_pcm(canaux: u16, frequence: u32, pcm: &[i16]) -> Result<(), String> {
        use windows_sys::Win32::Media::Audio::{
            waveOutClose, waveOutOpen, waveOutPrepareHeader, waveOutReset, waveOutUnprepareHeader, waveOutWrite, HWAVEOUT, WAVEFORMATEX, WAVEHDR,
            WAVE_FORMAT_PCM, WAVE_MAPPER,
        };
        const WHDR_DONE: u32 = 1;
        let format = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: canaux,
            nSamplesPerSec: frequence,
            nAvgBytesPerSec: frequence * canaux as u32 * 2,
            nBlockAlign: canaux * 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        unsafe {
            let mut sortie: HWAVEOUT = std::mem::zeroed();
            let code = waveOutOpen(&mut sortie, WAVE_MAPPER, &format, 0, 0, 0);
            if code != 0 {
                return Err(format!("waveOutOpen : code {code}"));
            }
            let mut entete: WAVEHDR = std::mem::zeroed();
            entete.lpData = pcm.as_ptr() as *mut u8;
            entete.dwBufferLength = (pcm.len() * 2) as u32;
            let taille = std::mem::size_of::<WAVEHDR>() as u32;
            let mut resultat = Ok(());
            if waveOutPrepareHeader(sortie, &mut entete, taille) != 0 || waveOutWrite(sortie, &mut entete, taille) != 0 {
                resultat = Err("ecriture refusee".to_string());
            } else {
                let limite = std::time::Instant::now() + std::time::Duration::from_secs(15);
                while std::ptr::read_volatile(std::ptr::addr_of!(entete.dwFlags)) & WHDR_DONE == 0 && std::time::Instant::now() < limite {
                    std::thread::sleep(std::time::Duration::from_millis(50));
                }
                if std::ptr::read_volatile(std::ptr::addr_of!(entete.dwFlags)) & WHDR_DONE == 0 {
                    resultat = Err("la lecture ne se termine pas (15 s)".to_string());
                }
            }
            waveOutReset(sortie);
            waveOutUnprepareHeader(sortie, &mut entete, taille);
            waveOutClose(sortie);
            resultat
        }
    }
}

/// Son joué au lancement, intégré à l'exécutable.
const SON_INTEGRE: &[u8] = include_bytes!("../assets/demarrage.mp3");

pub enum SonSource {
    Fichier(PathBuf),
    Integre,
}

/// Son joué au lancement : le son intégré, ou ton propre `demarrage.mp3` (dossier des réglages ou à côté de l'exécutable)
/// qui le remplace. Journal dans `son.txt` du dossier des réglages.
pub fn jouer_demarrage(reglages: &Path, attendre_moteur: bool) -> Option<std::thread::JoinHandle<()>> {
    let a_cote = std::env::current_exe().ok().and_then(|exe| exe.parent().map(|d| d.join("demarrage.mp3")));
    let perso = [Some(reglages.join("demarrage.mp3")), a_cote].into_iter().flatten().find(|f| f.is_file());
    let source = perso.map_or(SonSource::Integre, SonSource::Fichier);
    #[cfg(windows)]
    {
        let _ = std::fs::create_dir_all(reglages);
        return Some(fenetres::jouer(source, reglages.join("son.txt"), attendre_moteur));
    }
    #[cfg(not(windows))]
    {
        let _ = (source, attendre_moteur);
        None
    }
}
/// Lance le moteur et reste en veille légère pour lui garder l'icône TrumpTrumpGo.
pub fn lancer(racine: &Path, son: Option<std::thread::JoinHandle<()>>) -> Result<(), String> {
    let resultat = demarrer(racine);
    if let Err(message) = &resultat {
        // Le programme retombe alors sur son navigateur intégré ; la raison est gardée dans erreur.txt.
        ABANDON.store(true, std::sync::atomic::Ordering::Relaxed);
        let _ = std::fs::create_dir_all(racine);
        let _ = std::fs::write(racine.join("erreur.txt"), message);
    }
    if let Some(son) = son {
        let _ = son.join(); // laisse finir le son même si le lancement s'arrête tout de suite
    }
    resultat
}

fn demarrer(racine: &Path) -> Result<(), String> {
    let profil = racine.join("ProfilFirefox");
    // Le moteur vit dans %LOCALAPPDATA%\Programs : Windows refuse de le démarrer depuis le dossier des données.
    let programmes = racine.parent().unwrap_or(racine).join("Programs").join("TrumpTrumpGo");
    std::fs::create_dir_all(&programmes).map_err(|e| format!("Dossier du moteur impossible : {e}"))?;
    let exe = installer_moteur(&programmes, &profil)?;
    nettoyer_anciens(racine, ""); // anciennes copies placées dans le dossier des données
    preparer_profil(&profil).map_err(|e| format!("Profil impossible a preparer : {e}"))?;
    // Déjà ouvert : on demande seulement une nouvelle fenêtre (un deuxième moteur sur le même profil est refusé).
    if !fenetres::pids_moteur(NOM_MOTEUR).is_empty() {
        Command::new(&exe).arg("-profile").arg(&profil).arg("-new-window").spawn().map_err(|e| format!("Lancement impossible : {e}"))?;
        return Ok(());
    }
    Command::new(exe)
        .arg("-no-remote")
        .arg("-profile")
        .arg(&profil)
        .spawn()
        .map_err(|e| format!("Lancement impossible : {e}"))?;
    // Firefox peut se relancer lui-même au premier démarrage : on suit tous ses processus, pas un seul.
    let debut = std::time::Instant::now();
    let mut vu = false;
    loop {
        let pids = fenetres::pids_moteur(NOM_MOTEUR);
        if pids.is_empty() {
            if vu || debut.elapsed() > std::time::Duration::from_secs(30) {
                break;
            }
        } else {
            vu = true;
            fenetres::mettre_icone(pids.clone());
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_js_contient_les_reglages_memoire() {
        let texte = contenu_user_js();
        assert!(texte.contains("user_pref(\"dom.ipc.processCount\", 2);"));
        assert!(texte.contains("user_pref(\"browser.startup.homepage\", \"https://duckduckgo.com/?kak=-1"));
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
