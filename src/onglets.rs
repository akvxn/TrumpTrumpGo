//! Les onglets : chacun possède sa propre vue web.

use serde::Serialize;
use wry::WebView;

pub struct Onglet {
    pub id: u32,
    pub vue: WebView,
    pub titre: String,
    pub chargement: bool,
    /// Comptes du coffre proposés pour la page affichée.
    pub comptes: Vec<Compte>,
    /// Saisie en attente d'une réponse de l'utilisateur.
    pub saisie: Option<Saisie>,
}

#[derive(Serialize, Clone)]
pub struct Compte {
    pub id: u32,
    pub utilisateur: String,
}

pub struct Saisie {
    pub origine: String,
    pub utilisateur: String,
    pub mot_de_passe: String,
    pub mise_a_jour: bool,
}

/// Ce que la barre d'onglets a besoin de savoir.
#[derive(Serialize)]
pub struct Resume<'a> {
    pub id: u32,
    pub titre: &'a str,
    pub actif: bool,
    pub chargement: bool,
}

/// Position de l'onglet actif une fois l'onglet `ferme` retiré.
/// `restants` est le nombre d'onglets après fermeture (au moins 1).
pub fn actif_apres_fermeture(actif: usize, ferme: usize, restants: usize) -> usize {
    if ferme < actif {
        actif - 1
    } else {
        actif.min(restants - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fermer_avant_l_actif_garde_le_meme_onglet() {
        assert_eq!(actif_apres_fermeture(2, 0, 2), 1);
    }

    #[test]
    fn fermer_apres_l_actif_ne_change_rien() {
        assert_eq!(actif_apres_fermeture(0, 2, 2), 0);
    }

    #[test]
    fn fermer_l_actif_passe_au_suivant_ou_au_precedent() {
        assert_eq!(actif_apres_fermeture(1, 1, 2), 1);
        assert_eq!(actif_apres_fermeture(2, 2, 2), 1);
    }
}
