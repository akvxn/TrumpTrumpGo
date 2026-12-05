//! Transforme le texte de la barre d'adresse en URL.

use url::Url;

pub const ACCUEIL: &str = "https://duckduckgo.com/";

/// Une adresse web est ouverte telle quelle, tout le reste part sur DuckDuckGo.
pub fn resoudre(saisie: &str) -> String {
    let saisie = saisie.trim();
    if saisie.is_empty() {
        return ACCUEIL.to_string();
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

    recherche(saisie)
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

fn recherche(termes: &str) -> String {
    Url::parse_with_params(ACCUEIL, [("q", termes)])
        .expect("l'URL d'accueil est valide")
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saisie_vide_ouvre_l_accueil() {
        assert_eq!(resoudre("   "), ACCUEIL);
    }

    #[test]
    fn domaine_sans_protocole() {
        assert_eq!(resoudre("rust-lang.org"), "https://rust-lang.org/");
    }

    #[test]
    fn url_complete_conservee() {
        assert_eq!(resoudre("http://example.com/a?b=1"), "http://example.com/a?b=1");
    }

    #[test]
    fn adresses_locales() {
        assert_eq!(resoudre("localhost:3000"), "https://localhost:3000/");
        assert_eq!(resoudre("192.168.1.1"), "https://192.168.1.1/");
    }

    #[test]
    fn phrase_envoyee_a_duckduckgo() {
        assert_eq!(resoudre("langage rust"), "https://duckduckgo.com/?q=langage+rust");
    }

    #[test]
    fn nombre_et_mot_sont_des_recherches() {
        assert_eq!(resoudre("3.14"), "https://duckduckgo.com/?q=3.14");
        assert_eq!(resoudre("rust"), "https://duckduckgo.com/?q=rust");
    }

    #[test]
    fn javascript_n_est_jamais_execute() {
        assert!(resoudre("javascript:alert(1)").starts_with("https://duckduckgo.com/?q="));
    }
}
