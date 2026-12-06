//! Coffre à mots de passe local, chiffré par Windows (DPAPI) pour le compte ouvert.
//! Pas de mot de passe maître : le fichier est illisible depuis un autre compte ou un autre PC,
//! mais pas pour un programme lancé dans la même session Windows.

use std::{fs, io, path::PathBuf, ptr};

use serde::{Deserialize, Serialize};
use url::Url;
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    },
};

#[derive(Serialize, Deserialize, Clone)]
pub struct Identifiant {
    pub id: u32,
    pub site: String,
    pub utilisateur: String,
    pub mot_de_passe: String,
}

/// Ce que la page du coffre a le droit de voir : jamais les mots de passe.
#[derive(Serialize)]
pub struct Apercu<'a> {
    pub id: u32,
    pub site: &'a str,
    pub utilisateur: &'a str,
}

#[derive(Debug, PartialEq, Default)]
pub struct Bilan {
    pub ajoutes: usize,
    pub modifies: usize,
    pub ignores: usize,
}

#[derive(Debug, PartialEq)]
pub enum Situation {
    Connu,
    Nouveau,
    MiseAJour(u32),
}

/// Origine d'une page autorisée à utiliser le coffre : HTTPS, ou serveur local.
pub fn origine_page(adresse: &str) -> Option<String> {
    let url = Url::parse(adresse).ok()?;
    let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1"));
    (url.scheme() == "https" || (url.scheme() == "http" && local))
        .then(|| url.origin().ascii_serialization())
}

/// Vrai si l'adresse enregistrée désigne exactement le même hôte (au "www." près) et le même port.
fn meme_site(site: &str, origine: &str) -> bool {
    fn cle(adresse: &str) -> Option<(String, Option<u16>)> {
        let complete = if adresse.contains("://") {
            adresse.to_string()
        } else {
            format!("https://{adresse}")
        };
        let url = Url::parse(&complete).ok()?;
        if !matches!(url.scheme(), "http" | "https") {
            return None;
        }
        let hote = url.host_str()?;
        Some((hote.strip_prefix("www.").unwrap_or(hote).to_string(), url.port()))
    }
    cle(site).is_some_and(|c| Some(c) == cle(origine))
}

pub struct Coffre {
    fichier: PathBuf,
    entrees: Vec<Identifiant>,
}

impl Coffre {
    /// Un fichier présent mais illisible est une erreur : il ne doit surtout pas être écrasé.
    pub fn ouvrir(fichier: PathBuf) -> io::Result<Self> {
        let entrees = match fs::read(&fichier) {
            Ok(chiffre) => serde_json::from_slice(&dpapi(&chiffre, false)?)?,
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(e),
        };
        Ok(Self { fichier, entrees })
    }

    pub fn apercus(&self) -> Vec<Apercu<'_>> {
        self.entrees
            .iter()
            .map(|e| Apercu { id: e.id, site: &e.site, utilisateur: &e.utilisateur })
            .collect()
    }

    pub fn trouver(&self, id: u32) -> Option<&Identifiant> {
        self.entrees.iter().find(|e| e.id == id)
    }

    pub fn correspondants(&self, origine: &str) -> Vec<&Identifiant> {
        self.entrees.iter().filter(|e| meme_site(&e.site, origine)).collect()
    }

    /// Que faire d'une saisie relevée sur une page ?
    pub fn situation(&self, origine: &str, utilisateur: &str, mot_de_passe: &str) -> Situation {
        let utilisateur = utilisateur.trim();
        match self.correspondants(origine).into_iter().find(|e| e.utilisateur == utilisateur) {
            Some(e) if e.mot_de_passe == mot_de_passe => Situation::Connu,
            Some(e) => Situation::MiseAJour(e.id),
            None => Situation::Nouveau,
        }
    }

    pub fn enregistrer_saisie(&mut self, origine: &str, utilisateur: &str, mot_de_passe: &str) -> io::Result<()> {
        match self.situation(origine, utilisateur, mot_de_passe) {
            Situation::Connu => Ok(()),
            Situation::Nouveau => self.ajouter(origine, utilisateur, mot_de_passe).map(|_| ()),
            Situation::MiseAJour(id) => self.modifier(|entrees| {
                if let Some(e) = entrees.iter_mut().find(|e| e.id == id) {
                    e.mot_de_passe = mot_de_passe.to_string();
                }
            }),
        }
    }

    pub fn ajouter(&mut self, site: &str, utilisateur: &str, mot_de_passe: &str) -> io::Result<Bilan> {
        let mut bilan = Bilan::default();
        self.modifier(|entrees| fusionner(entrees, site, utilisateur, mot_de_passe, &mut bilan))?;
        Ok(bilan)
    }

    pub fn supprimer(&mut self, id: u32) -> io::Result<()> {
        self.modifier(|entrees| entrees.retain(|e| e.id != id))
    }

    /// Importe le CSV exporté par Chrome, Edge, Brave ou Firefox.
    pub fn importer(&mut self, contenu: &str) -> io::Result<Bilan> {
        let lignes = lire_csv(contenu)?;
        let mut bilan = Bilan::default();
        self.modifier(|entrees| {
            for [site, utilisateur, mot_de_passe] in &lignes {
                fusionner(entrees, site, utilisateur, mot_de_passe, &mut bilan);
            }
        })?;
        Ok(bilan)
    }

    /// Les changements ne sont gardés que si l'écriture sur le disque réussit.
    fn modifier(&mut self, changement: impl FnOnce(&mut Vec<Identifiant>)) -> io::Result<()> {
        let mut copie = self.entrees.clone();
        changement(&mut copie);
        let chiffre = dpapi(&serde_json::to_vec(&copie)?, true)?;
        if let Some(dossier) = self.fichier.parent() {
            fs::create_dir_all(dossier)?;
        }
        let provisoire = self.fichier.with_extension("tmp");
        fs::write(&provisoire, chiffre)?;
        fs::rename(&provisoire, &self.fichier)?;
        self.entrees = copie;
        Ok(())
    }
}

fn fusionner(
    entrees: &mut Vec<Identifiant>,
    site: &str,
    utilisateur: &str,
    mot_de_passe: &str,
    bilan: &mut Bilan,
) {
    let (site, utilisateur) = (site.trim(), utilisateur.trim());
    if site.is_empty() || mot_de_passe.is_empty() {
        bilan.ignores += 1;
        return;
    }
    if let Some(e) = entrees.iter_mut().find(|e| e.site == site && e.utilisateur == utilisateur) {
        if e.mot_de_passe == mot_de_passe {
            bilan.ignores += 1;
        } else {
            e.mot_de_passe = mot_de_passe.to_string();
            bilan.modifies += 1;
        }
        return;
    }
    let id = entrees.iter().map(|e| e.id).max().unwrap_or(0) + 1;
    entrees.push(Identifiant {
        id,
        site: site.to_string(),
        utilisateur: utilisateur.to_string(),
        mot_de_passe: mot_de_passe.to_string(),
    });
    bilan.ajoutes += 1;
}

/// Renvoie les triplets [site, utilisateur, mot de passe].
fn lire_csv(contenu: &str) -> io::Result<Vec<[String; 3]>> {
    let invalide = |raison: &str| io::Error::new(io::ErrorKind::InvalidData, raison.to_string());
    let mut lecteur = csv::ReaderBuilder::new()
        .flexible(true)
        .from_reader(contenu.trim_start_matches('\u{feff}').as_bytes());
    let entetes = lecteur.headers().map_err(|_| invalide("fichier CSV illisible"))?.clone();
    let colonne = |nom: &str| entetes.iter().position(|e| e.trim().eq_ignore_ascii_case(nom));
    let (Some(url), Some(utilisateur), Some(mdp)) =
        (colonne("url"), colonne("username"), colonne("password"))
    else {
        return Err(invalide("colonnes url, username et password introuvables"));
    };
    lecteur
        .records()
        .map(|ligne| {
            // Le message d'erreur ne reprend jamais le contenu de la ligne.
            let ligne = ligne.map_err(|_| invalide("une ligne du CSV est illisible"))?;
            Ok([url, utilisateur, mdp].map(|i| ligne.get(i).unwrap_or("").to_string()))
        })
        .collect()
}

/// Chiffre ou déchiffre avec la clé du compte Windows.
fn dpapi(donnees: &[u8], chiffrer: bool) -> io::Result<Vec<u8>> {
    let entree = CRYPT_INTEGER_BLOB {
        cbData: u32::try_from(donnees.len()).map_err(io::Error::other)?,
        pbData: donnees.as_ptr().cast_mut(),
    };
    let mut sortie = CRYPT_INTEGER_BLOB { cbData: 0, pbData: ptr::null_mut() };
    // SAFETY : `entree` pointe sur `donnees` pendant tout l'appel et n'est pas modifiée ;
    // `sortie` est allouée par Windows, copiée puis libérée avec LocalFree.
    unsafe {
        let reussi = if chiffrer {
            CryptProtectData(
                &entree, ptr::null(), ptr::null(), ptr::null(), ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN, &mut sortie,
            )
        } else {
            CryptUnprotectData(
                &entree, ptr::null_mut(), ptr::null(), ptr::null(), ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN, &mut sortie,
            )
        };
        if reussi == 0 {
            return Err(io::Error::last_os_error());
        }
        let resultat = std::slice::from_raw_parts(sortie.pbData, sortie.cbData as usize).to_vec();
        LocalFree(sortie.pbData.cast());
        Ok(resultat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    // Uniquement de faux identifiants.
    fn fichier(nom: &str) -> PathBuf {
        std::env::temp_dir()
            .join(format!("ttg-coffre-{nom}-{}", std::process::id()))
            .join("coffre.bin")
    }

    fn nettoyer(fichier: &Path) {
        let _ = fs::remove_dir_all(fichier.parent().unwrap());
    }

    #[test]
    fn enregistre_chiffre_et_relit() {
        let f = fichier("relecture");
        let mut coffre = Coffre::ouvrir(f.clone()).unwrap();
        coffre.ajouter("https://exemple.test", "canard", "faux-secret-123").unwrap();
        let brut = fs::read(&f).unwrap();
        assert!(!brut.windows(15).any(|w| w == b"faux-secret-123"));
        let relu = Coffre::ouvrir(f.clone()).unwrap();
        assert_eq!(relu.trouver(1).unwrap().mot_de_passe, "faux-secret-123");
        nettoyer(&f);
    }

    #[test]
    fn importe_chrome_et_firefox_sans_doublon() {
        let f = fichier("import");
        let mut coffre = Coffre::ouvrir(f.clone()).unwrap();
        let chrome = "name,url,username,password\nA,https://a.test,moi,\"x,y\"\nB,https://b.test,moi,\n";
        let bilan = coffre.importer(chrome).unwrap();
        assert_eq!(bilan, Bilan { ajoutes: 1, modifies: 0, ignores: 1 });
        let firefox = "\"url\",\"username\",\"password\",\"httpRealm\"\n\"https://a.test\",\"moi\",\"nouveau\",\"\"\n";
        let bilan = coffre.importer(firefox).unwrap();
        assert_eq!(bilan, Bilan { ajoutes: 0, modifies: 1, ignores: 0 });
        assert_eq!(coffre.apercus().len(), 1);
        nettoyer(&f);
    }

    #[test]
    fn refuse_un_mauvais_fichier() {
        let f = fichier("mauvais");
        assert!(Coffre::ouvrir(f.clone()).unwrap().importer("a,b\n1,2\n").is_err());
        fs::create_dir_all(f.parent().unwrap()).unwrap();
        fs::write(&f, b"pas un coffre").unwrap();
        assert!(Coffre::ouvrir(f.clone()).is_err());
        nettoyer(&f);
    }

    #[test]
    fn seul_le_bon_site_correspond() {
        let origine = "https://exemple.test";
        assert!(meme_site("https://www.exemple.test/connexion", origine));
        assert!(meme_site("exemple.test", origine));
        assert!(!meme_site("https://exemple.test.pirate.test", origine));
        assert!(!meme_site("https://pirate.test/?u=exemple.test", origine));
        assert!(!meme_site("https://autre.exemple.test", origine));
        assert!(!meme_site("https://exemple.test:8443", origine));
        assert!(!meme_site("android://exemple.test", origine));
    }

    #[test]
    fn les_pages_non_chiffrees_sont_refusees() {
        assert_eq!(origine_page("http://exemple.test/"), None);
        assert_eq!(origine_page("data:text/html,x"), None);
        assert_eq!(origine_page("https://exemple.test/a?b").as_deref(), Some("https://exemple.test"));
        assert!(origine_page("http://127.0.0.1:8000/").is_some());
    }

    #[test]
    fn saisie_nouvelle_connue_puis_modifiee() {
        let f = fichier("saisie");
        let mut coffre = Coffre::ouvrir(f.clone()).unwrap();
        let o = "https://exemple.test";
        assert_eq!(coffre.situation(o, "moi", "faux-1"), Situation::Nouveau);
        coffre.enregistrer_saisie(o, "moi", "faux-1").unwrap();
        assert_eq!(coffre.situation(o, "moi", "faux-1"), Situation::Connu);
        assert_eq!(coffre.situation(o, "moi", "faux-2"), Situation::MiseAJour(1));
        coffre.enregistrer_saisie(o, "moi", "faux-2").unwrap();
        assert_eq!(coffre.apercus().len(), 1);
        assert_eq!(coffre.trouver(1).unwrap().mot_de_passe, "faux-2");
        nettoyer(&f);
    }

    #[test]
    fn l_apercu_ne_contient_aucun_mot_de_passe() {
        let f = fichier("apercu");
        let mut coffre = Coffre::ouvrir(f.clone()).unwrap();
        coffre.ajouter("https://a.test", "moi", "faux-secret-123").unwrap();
        assert!(!serde_json::to_string(&coffre.apercus()).unwrap().contains("faux-secret"));
        nettoyer(&f);
    }
}
