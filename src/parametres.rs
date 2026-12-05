//! Réglages de l'utilisateur, enregistrés au format JSON.

use std::{fs, io, path::Path};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Auto,
    Clair,
    Sombre,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Accent {
    #[default]
    Orange,
    Bleu,
    Violet,
    Vert,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FiltreAdulte {
    Strict,
    #[default]
    Modere,
    Desactive,
}

const REGIONS: &[&str] = &["", "fr-fr", "be-fr", "ch-fr", "ca-fr", "us-en", "uk-en"];

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Parametres {
    pub theme: Theme,
    pub accent: Accent,
    /// Vide : l'accueil DuckDuckGo.
    pub page_accueil: String,
    pub filtre: FiltreAdulte,
    /// Vide : région choisie par DuckDuckGo.
    pub region: String,
    pub zoom: u16,
}

impl Default for Parametres {
    fn default() -> Self {
        Self {
            theme: Theme::default(),
            accent: Accent::default(),
            page_accueil: String::new(),
            filtre: FiltreAdulte::default(),
            region: String::new(),
            zoom: 100,
        }
    }
}

impl Parametres {
    /// Corrige les valeurs hors limites (fichier modifié à la main, par exemple).
    pub fn valider(mut self) -> Self {
        self.zoom = self.zoom.clamp(50, 200);
        if !REGIONS.contains(&self.region.as_str()) {
            self.region.clear();
        }
        self.page_accueil = self.page_accueil.trim().to_string();
        self
    }

    /// Un fichier absent ou illisible redonne les réglages par défaut.
    pub fn charger(fichier: &Path) -> Self {
        fs::read_to_string(fichier)
            .ok()
            .and_then(|texte| serde_json::from_str::<Self>(&texte).ok())
            .unwrap_or_default()
            .valider()
    }

    pub fn enregistrer(&self, fichier: &Path) -> io::Result<()> {
        if let Some(dossier) = fichier.parent() {
            fs::create_dir_all(dossier)?;
        }
        fs::write(fichier, serde_json::to_string_pretty(self)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valeurs_hors_limites_corrigees() {
        let p = Parametres { zoom: 5000, region: "xx".into(), ..Default::default() }.valider();
        assert_eq!(p.zoom, 200);
        assert_eq!(p.region, "");
    }

    #[test]
    fn fichier_partiel_complete_par_defaut() {
        let p: Parametres = serde_json::from_str(r#"{"theme":"sombre"}"#).unwrap();
        assert_eq!(p.theme, Theme::Sombre);
        assert_eq!(p.zoom, 100);
    }

    #[test]
    fn enregistrement_puis_relecture() {
        let fichier = std::env::temp_dir()
            .join(format!("ttg-test-{}", std::process::id()))
            .join("parametres.json");
        let p = Parametres { accent: Accent::Violet, zoom: 125, ..Default::default() };
        p.enregistrer(&fichier).unwrap();
        assert_eq!(Parametres::charger(&fichier), p);
        fs::remove_dir_all(fichier.parent().unwrap()).unwrap();
    }
}
