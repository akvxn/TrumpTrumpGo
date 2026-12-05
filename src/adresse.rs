//! Transforme le texte de la barre d'adresse en URL.

use url::Url;

use crate::parametres::{FiltreAdulte, Parametres};

const DUCKDUCKGO: &str = "https://duckduckgo.com/";

/// Réglages de DuckDuckGo qui masquent ses invitations à installer son navigateur.
/// Non documentés par DuckDuckGo : ils peuvent changer sans préavis.
const SANS_INVITATIONS: [(&str, &str); 6] = [
    ("kak", "-1"),
    ("kax", "-1"),
    ("kaq", "-1"),
    ("kap", "-1"),
    ("kao", "-1"),
    ("kau", "-1"),
];

/// La page d'accueil choisie, ou celle de DuckDuckGo.
pub fn accueil(parametres: &Parametres) -> String {
    if parametres.page_accueil.is_empty() {
        duckduckgo(None, parametres)
    } else {
        resoudre(&parametres.page_accueil, parametres)
    }
}

/// Une adresse web est ouverte telle quelle, tout le reste part sur DuckDuckGo.
pub fn resoudre(saisie: &str, parametres: &Parametres) -> String {
    let saisie = saisie.trim();
    if saisie.is_empty() {
        return duckduckgo(None, parametres);
    }

    let minuscules = saisie.to_ascii_lowercase();
    if minuscules.starts_with("http://") || minuscules.starts_with("https://") {
        if let Ok(url) = Url::parse(saisie) {
            return url.into();
        }
    } else if !saisie.contains(char::is_whitespace) {
        if let Ok(url) = Url::parse(&format!("https://{saisie}")) {
            // "nom@domaine.fr" est une recherche, pas une adresse.
            if url.username().is_empty() && url.host_str().is_some_and(|h| ressemble_a_un_hote(h, saisie)) {
                return url.into();
            }
        }
    }

    duckduckgo(Some(saisie), parametres)
}

fn ressemble_a_un_hote(hote: &str, saisie: &str) -> bool {
    if hote == "localhost" {
        return true;
    }
    if hote.parse::<std::net::Ipv4Addr>().is_ok() {
        // Évite que "3.14" soit interprété comme une adresse IP.
        return saisie.starts_with(hote);
    }
    hote.rsplit_once('.')
        .is_some_and(|(nom, extension)| !nom.is_empty() && extension.len() >= 2)
}

/// Construit une adresse DuckDuckGo avec les préférences de recherche.
fn duckduckgo(termes: Option<&str>, parametres: &Parametres) -> String {
    let mut options: Vec<(&str, &str)> = Vec::new();
    if let Some(termes) = termes {
        options.push(("q", termes));
    }
    match parametres.filtre {
        FiltreAdulte::Strict => options.push(("kp", "1")),
        FiltreAdulte::Modere => {}
        FiltreAdulte::Desactive => options.push(("kp", "-2")),
    }
    if !parametres.region.is_empty() {
        options.push(("kl", &parametres.region));
    }
    options.extend(SANS_INVITATIONS);
    Url::parse_with_params(DUCKDUCKGO, options)
        .expect("l'URL de DuckDuckGo est valide")
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    const MASQUES: &str = "kak=-1&kax=-1&kaq=-1&kap=-1&kao=-1&kau=-1";

    fn ddg(debut: &str) -> String {
        let lien = if debut.is_empty() { "?".to_string() } else { format!("?{debut}&") };
        format!("{DUCKDUCKGO}{lien}{MASQUES}")
    }

    fn defaut(saisie: &str) -> String {
        resoudre(saisie, &Parametres::default())
    }

    #[test]
    fn saisie_vide_ouvre_l_accueil() {
        assert_eq!(defaut("   "), ddg(""));
    }

    #[test]
    fn domaine_sans_protocole() {
        assert_eq!(defaut("rust-lang.org"), "https://rust-lang.org/");
    }

    #[test]
    fn url_complete_conservee() {
        assert_eq!(defaut("http://example.com/a?b=1"), "http://example.com/a?b=1");
    }

    #[test]
    fn adresses_locales() {
        assert_eq!(defaut("localhost:3000"), "https://localhost:3000/");
        assert_eq!(defaut("192.168.1.1"), "https://192.168.1.1/");
    }

    #[test]
    fn phrase_envoyee_a_duckduckgo() {
        assert_eq!(defaut("langage rust"), ddg("q=langage+rust"));
    }

    #[test]
    fn nombre_et_mot_sont_des_recherches() {
        assert_eq!(defaut("3.14"), ddg("q=3.14"));
        assert_eq!(defaut("rust"), ddg("q=rust"));
    }

    #[test]
    fn javascript_n_est_jamais_execute() {
        assert!(defaut("javascript:alert(1)").starts_with("https://duckduckgo.com/?q="));
    }

    #[test]
    fn preferences_ajoutees_a_la_recherche() {
        let p = Parametres { filtre: FiltreAdulte::Strict, region: "fr-fr".into(), ..Default::default() };
        assert_eq!(resoudre("rust", &p), ddg("q=rust&kp=1&kl=fr-fr"));
        assert_eq!(accueil(&p), ddg("kp=1&kl=fr-fr"));
    }

    #[test]
    fn page_d_accueil_personnalisee() {
        let p = Parametres { page_accueil: "rust-lang.org".into(), ..Default::default() };
        assert_eq!(accueil(&p), "https://rust-lang.org/");
    }
}
