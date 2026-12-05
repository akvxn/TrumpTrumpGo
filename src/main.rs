// Pas de fenêtre de console derrière le navigateur en version finale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adresse;
mod parametres;

use std::path::PathBuf;

use serde::Deserialize;
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::windows::{IconExtWindows, WindowBuilderExtWindows},
    window::{Icon, Window, WindowBuilder},
};
use wry::{
    http::Request, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder, WebViewExtWindows,
};

use parametres::{Parametres, Theme};

const HAUTEUR_BARRE: f64 = 58.0;
const NOM: &str = "TrumpTrumpGo";
const STYLE: &str = include_str!("theme.css");

enum Action {
    Barre(String),
    Reglages(String),
    Chargement(bool, String),
    Titre(String),
    NouvelleFenetre(String),
}

/// Messages envoyés par la page des paramètres.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum Message {
    Pret,
    Enregistrer { parametres: Parametres },
    Effacer,
    Fermer,
}

struct Navigateur {
    fenetre: Window,
    barre: WebView,
    page: WebView,
    reglages: WebView,
    parametres: Parametres,
    fichier: PathBuf,
    reglages_ouverts: bool,
}

impl Navigateur {
    fn redimensionner(&self) -> wry::Result<()> {
        let (zone_barre, zone_page) = zones(&self.fenetre);
        self.barre.set_bounds(zone_barre)?;
        self.page.set_bounds(zone_page)?;
        self.reglages.set_bounds(zone_page)
    }

    fn afficher_reglages(&mut self, ouvrir: bool) -> wry::Result<()> {
        self.reglages_ouverts = ouvrir;
        if ouvrir {
            self.reglages.evaluate_script(&format!("remplir({})", json(&self.parametres)))?;
        }
        self.reglages.set_visible(ouvrir)?;
        self.page.set_visible(!ouvrir)?;
        if ouvrir {
            self.reglages.focus()?;
        }
        self.barre.evaluate_script(&format!("reglagesOuverts({ouvrir})"))
    }

    fn appliquer_parametres(&self) -> wry::Result<()> {
        let (theme_fenetre, theme_web) = match self.parametres.theme {
            Theme::Auto => (None, wry::Theme::Auto),
            Theme::Clair => (Some(tao::window::Theme::Light), wry::Theme::Light),
            Theme::Sombre => (Some(tao::window::Theme::Dark), wry::Theme::Dark),
        };
        self.fenetre.set_theme(theme_fenetre);
        let script = format!("appliquer({})", json(&self.parametres));
        for vue in [&self.barre, &self.reglages] {
            vue.set_theme(theme_web)?;
            vue.evaluate_script(&script)?;
        }
        self.page.set_theme(theme_web)?;
        self.page.zoom(f64::from(self.parametres.zoom) / 100.0)
    }

    fn aller(&mut self, url: &str) -> wry::Result<()> {
        if self.reglages_ouverts {
            self.afficher_reglages(false)?;
        }
        self.page.load_url(url)
    }

    fn commande_barre(&mut self, commande: &str) -> wry::Result<()> {
        match commande {
            "pret" => {
                self.appliquer_parametres()?;
                let url = self.page.url()?;
                self.barre.evaluate_script(&format!("afficherAdresse({})", json(&url)))
            }
            "retour" => self.page.evaluate_script("history.back()"),
            "avance" => self.page.evaluate_script("history.forward()"),
            "recharger" => self.page.evaluate_script("location.reload()"),
            "accueil" => self.aller(&adresse::accueil(&self.parametres)),
            "parametres" => self.afficher_reglages(!self.reglages_ouverts),
            autre => match autre.strip_prefix("aller:") {
                Some(saisie) => self.aller(&adresse::resoudre(saisie, &self.parametres)),
                None => Ok(()),
            },
        }
    }

    fn commande_reglages(&mut self, texte: &str) -> wry::Result<()> {
        match serde_json::from_str::<Message>(texte) {
            Ok(Message::Pret) => self.appliquer_parametres(),
            Ok(Message::Enregistrer { parametres }) => {
                self.parametres = parametres.valider();
                let reussi = match self.parametres.enregistrer(&self.fichier) {
                    Ok(()) => true,
                    Err(erreur) => {
                        eprintln!("Paramètres non enregistrés : {erreur}");
                        false
                    }
                };
                self.appliquer_parametres()?;
                self.reglages.evaluate_script(&format!("confirmerEnregistrement({reussi})"))
            }
            Ok(Message::Effacer) => {
                self.page.clear_all_browsing_data()?;
                self.reglages.evaluate_script("confirmerEffacement()")
            }
            Ok(Message::Fermer) => self.afficher_reglages(false),
            Err(erreur) => {
                eprintln!("Message ignoré : {erreur}");
                Ok(())
            }
        }
    }

    fn traiter(&mut self, action: Action) -> wry::Result<()> {
        match action {
            Action::Barre(commande) => self.commande_barre(&commande),
            Action::Reglages(message) => self.commande_reglages(&message),
            Action::Chargement(en_cours, url) => self.barre.evaluate_script(&format!(
                "afficherAdresse({}); chargement({en_cours})",
                json(&url)
            )),
            Action::Titre(titre) => {
                self.fenetre.set_title(&format!("{titre} - {NOM}"));
                Ok(())
            }
            Action::NouvelleFenetre(url) => {
                if est_web(&url) {
                    self.aller(&url)
                } else {
                    Ok(())
                }
            }
        }
    }
}

/// La sérialisation JSON empêche un texte (une URL, par exemple) d'injecter du script.
fn json<T: serde::Serialize + ?Sized>(valeur: &T) -> String {
    serde_json::to_string(valeur).expect("valeur toujours sérialisable")
}

fn est_web(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://")
}

fn zones(fenetre: &Window) -> (Rect, Rect) {
    let taille: LogicalSize<f64> = fenetre.inner_size().to_logical(fenetre.scale_factor());
    let barre = Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: LogicalSize::new(taille.width, HAUTEUR_BARRE).into(),
    };
    let page = Rect {
        position: LogicalPosition::new(0.0, HAUTEUR_BARRE).into(),
        size: LogicalSize::new(taille.width, (taille.height - HAUTEUR_BARRE).max(0.0)).into(),
    };
    (barre, page)
}

fn dossier(variable: &str) -> PathBuf {
    std::env::var_os(variable)
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join(NOM)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let fichier = dossier("APPDATA").join("parametres.json");
    let parametres = Parametres::charger(&fichier);
    // Cookies et cache restent hors du dossier de l'exécutable.
    let mut contexte = WebContext::new(Some(dossier("LOCALAPPDATA").join("Profil")));

    let boucle = EventLoopBuilder::<Action>::with_user_event().build();
    // L'icône n° 1 est celle intégrée à l'exécutable par build.rs.
    let icone = Icon::from_resource(1, None).ok();
    let fenetre = WindowBuilder::new()
        .with_title(NOM)
        .with_inner_size(LogicalSize::new(1200.0, 800.0))
        .with_min_inner_size(LogicalSize::new(480.0, 360.0))
        .with_window_icon(icone.clone())
        .with_taskbar_icon(icone)
        .build(&boucle)?;
    let (zone_barre, zone_page) = zones(&fenetre);

    // Seules nos deux pages internes peuvent envoyer des commandes à Rust.
    let envoi = boucle.create_proxy();
    let barre = WebViewBuilder::with_web_context(&mut contexte)
        .with_html(include_str!("barre.html").replace("/*STYLE*/", STYLE))
        .with_bounds(zone_barre)
        .with_ipc_handler(move |requete: Request<String>| {
            let _ = envoi.send_event(Action::Barre(requete.into_body()));
        })
        .build_as_child(&fenetre)?;

    let envoi_chargement = boucle.create_proxy();
    let envoi_titre = boucle.create_proxy();
    let envoi_fenetre = boucle.create_proxy();
    let page = WebViewBuilder::with_web_context(&mut contexte)
        .with_url(adresse::accueil(&parametres))
        .with_bounds(zone_page)
        .with_navigation_handler(|url| est_web(&url) || url == "about:blank")
        .with_on_page_load_handler(move |etape, url| {
            let en_cours = matches!(etape, PageLoadEvent::Started);
            let _ = envoi_chargement.send_event(Action::Chargement(en_cours, url));
        })
        .with_document_title_changed_handler(move |titre| {
            let _ = envoi_titre.send_event(Action::Titre(titre));
        })
        // Un seul onglet : les liens "nouvelle fenêtre" s'ouvrent sur place.
        .with_new_window_req_handler(move |url| {
            let _ = envoi_fenetre.send_event(Action::NouvelleFenetre(url));
            false
        })
        .build_as_child(&fenetre)?;

    let envoi_reglages = boucle.create_proxy();
    let reglages = WebViewBuilder::with_web_context(&mut contexte)
        .with_html(include_str!("parametres.html").replace("/*STYLE*/", STYLE))
        .with_bounds(zone_page)
        .with_visible(false)
        .with_ipc_handler(move |requete: Request<String>| {
            let _ = envoi_reglages.send_event(Action::Reglages(requete.into_body()));
        })
        .build_as_child(&fenetre)?;

    let mut navigateur = Navigateur {
        fenetre,
        barre,
        page,
        reglages,
        parametres,
        fichier,
        reglages_ouverts: false,
    };

    boucle.run(move |evenement, _, controle| {
        *controle = ControlFlow::Wait;
        let resultat = match evenement {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *controle = ControlFlow::Exit;
                Ok(())
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => navigateur.redimensionner(),
            Event::UserEvent(action) => navigateur.traiter(action),
            _ => Ok(()),
        };
        if let Err(erreur) = resultat {
            eprintln!("Erreur : {erreur}");
        }
    })
}
