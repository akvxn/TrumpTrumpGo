// Pas de fenêtre de console derrière le navigateur en version finale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adresse;
mod onglets;
mod parametres;

use std::path::PathBuf;

use serde::Deserialize;
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    platform::windows::{IconExtWindows, WindowBuilderExtWindows},
    window::{Icon, ResizeDirection, Window, WindowBuilder},
};
use wry::{
    http::Request, PageLoadEvent, Rect, WebContext, WebView, WebViewBuilder, WebViewExtWindows,
};

use onglets::{Onglet, Resume};
use parametres::{Parametres, Theme};

/// Barre de titre (onglets et boutons de fenêtre) et barre d'outils.
const HAUTEUR_BARRE: f64 = 98.0;
const NOM: &str = "TrumpTrumpGo";
const STYLE: &str = include_str!("theme.css");

enum Action {
    Barre(String),
    Reglages(String),
    Chargement(u32, bool, String),
    Titre(u32, String),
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
    barre: WebView,
    onglets: Vec<Onglet>,
    actif: usize,
    prochain_id: u32,
    reglages: WebView,
    // Le contexte et la fenêtre sont déclarés après les vues, pour être détruits après elles.
    contexte: WebContext,
    fenetre: Window,
    envoi: EventLoopProxy<Action>,
    parametres: Parametres,
    fichier: PathBuf,
    reglages_ouverts: bool,
}

impl Navigateur {
    fn page(&self) -> &WebView {
        &self.onglets[self.actif].vue
    }

    fn position(&self, id: u32) -> Option<usize> {
        self.onglets.iter().position(|o| o.id == id)
    }

    fn nouvel_onglet(&mut self, url: &str) -> wry::Result<()> {
        let id = self.prochain_id;
        self.prochain_id += 1;
        let vue = creer_page(&mut self.contexte, &self.fenetre, &self.envoi, id, url)?;
        appliquer_a_la_page(&vue, &self.parametres)?;
        self.onglets.push(Onglet { id, vue, titre: String::new(), chargement: true });
        self.activer(self.onglets.len() - 1)
    }

    fn activer(&mut self, position: usize) -> wry::Result<()> {
        self.actif = position;
        if self.reglages_ouverts {
            self.reglages_ouverts = false;
            self.reglages.set_visible(false)?;
            self.barre.evaluate_script("reglagesOuverts(false)")?;
        }
        for (i, onglet) in self.onglets.iter().enumerate() {
            onglet.vue.set_visible(i == position)?;
        }
        self.page().focus()?;
        self.actualiser_barre()
    }

    /// Renvoie `false` quand il ne reste plus d'onglet.
    fn fermer_onglet(&mut self, id: u32) -> wry::Result<bool> {
        let Some(position) = self.position(id) else {
            return Ok(true);
        };
        if self.onglets.len() == 1 {
            return Ok(false);
        }
        self.onglets.remove(position);
        let suivant = onglets::actif_apres_fermeture(self.actif, position, self.onglets.len());
        if self.reglages_ouverts {
            self.actif = suivant;
            self.actualiser_barre()?;
        } else {
            self.activer(suivant)?;
        }
        Ok(true)
    }

    /// Redessine les onglets, l'adresse et le titre de la fenêtre.
    fn actualiser_barre(&self) -> wry::Result<()> {
        let liste: Vec<Resume> = self
            .onglets
            .iter()
            .enumerate()
            .map(|(i, o)| Resume {
                id: o.id,
                titre: &o.titre,
                actif: i == self.actif,
                chargement: o.chargement,
            })
            .collect();
        let onglet = &self.onglets[self.actif];
        self.fenetre.set_title(&if onglet.titre.is_empty() {
            NOM.to_string()
        } else {
            format!("{} - {NOM}", onglet.titre)
        });
        // Une vue tout juste créée n'a pas forcément encore d'adresse.
        let url = onglet.vue.url().unwrap_or_default();
        self.barre.evaluate_script(&format!(
            "afficherOnglets({}); afficherAdresse({})",
            json(&liste),
            json(&url)
        ))
    }

    fn redimensionner(&self) -> wry::Result<()> {
        let (zone_barre, zone_page) = zones(&self.fenetre);
        self.barre.set_bounds(zone_barre)?;
        for onglet in &self.onglets {
            onglet.vue.set_bounds(zone_page)?;
        }
        self.reglages.set_bounds(zone_page)?;
        self.signaler_agrandissement()
    }

    /// Met à jour l'icône du bouton agrandir / restaurer.
    fn signaler_agrandissement(&self) -> wry::Result<()> {
        self.barre
            .evaluate_script(&format!("fenetreAgrandie({})", self.fenetre.is_maximized()))
    }

    fn afficher_reglages(&mut self, ouvrir: bool) -> wry::Result<()> {
        self.reglages_ouverts = ouvrir;
        if ouvrir {
            self.reglages.evaluate_script(&format!("remplir({})", json(&self.parametres)))?;
        }
        self.reglages.set_visible(ouvrir)?;
        self.page().set_visible(!ouvrir)?;
        if ouvrir {
            self.reglages.focus()?;
        }
        self.barre.evaluate_script(&format!("reglagesOuverts({ouvrir})"))
    }

    fn appliquer_parametres(&self) -> wry::Result<()> {
        let (theme_fenetre, theme_web) = themes(self.parametres.theme);
        self.fenetre.set_theme(theme_fenetre);
        let script = format!("appliquer({})", json(&self.parametres));
        for vue in [&self.barre, &self.reglages] {
            vue.set_theme(theme_web)?;
            vue.evaluate_script(&script)?;
        }
        for onglet in &self.onglets {
            appliquer_a_la_page(&onglet.vue, &self.parametres)?;
        }
        Ok(())
    }

    fn aller(&mut self, url: &str) -> wry::Result<()> {
        if self.reglages_ouverts {
            self.afficher_reglages(false)?;
        }
        self.page().load_url(url)
    }

    /// Renvoie `false` quand le navigateur doit se fermer.
    fn commande_barre(&mut self, commande: &str) -> wry::Result<bool> {
        let (nom, valeur) = commande.split_once(':').unwrap_or((commande, ""));
        match nom {
            "pret" => {
                self.appliquer_parametres()?;
                self.actualiser_barre()?;
                self.signaler_agrandissement()?;
            }
            // La barre de titre de Windows est remplacée par la nôtre.
            // Un déplacement refusé par le système est sans conséquence.
            "glisser" => {
                let _ = self.fenetre.drag_window();
            }
            "etirer" => {
                if !self.fenetre.is_maximized() {
                    let _ = self.fenetre.drag_resize_window(ResizeDirection::North);
                }
            }
            "reduire" => self.fenetre.set_minimized(true),
            "agrandir" => self.fenetre.set_maximized(!self.fenetre.is_maximized()),
            "quitter" => return Ok(false),
            "retour" =>self.page().evaluate_script("history.back()")?,
            "avance" => self.page().evaluate_script("history.forward()")?,
            "recharger" => self.page().evaluate_script("location.reload()")?,
            "accueil" => self.aller(&adresse::accueil(&self.parametres))?,
            "parametres" => self.afficher_reglages(!self.reglages_ouverts)?,
            "aller" => self.aller(&adresse::resoudre(valeur, &self.parametres))?,
            "nouvel" => self.nouvel_onglet(&adresse::accueil(&self.parametres))?,
            "activer" => {
                if let Some(position) = valeur.parse().ok().and_then(|id| self.position(id)) {
                    self.activer(position)?;
                }
            }
            "fermer" => {
                if let Ok(id) = valeur.parse() {
                    return self.fermer_onglet(id);
                }
            }
            _ => {}
        }
        Ok(true)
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
                self.page().clear_all_browsing_data()?;
                self.reglages.evaluate_script("confirmerEffacement()")
            }
            Ok(Message::Fermer) => self.afficher_reglages(false),
            Err(erreur) => {
                eprintln!("Message ignoré : {erreur}");
                Ok(())
            }
        }
    }

    /// Renvoie `false` quand le navigateur doit se fermer.
    fn traiter(&mut self, action: Action) -> wry::Result<bool> {
        match action {
            Action::Barre(commande) => return self.commande_barre(&commande),
            Action::Reglages(message) => self.commande_reglages(&message)?,
            Action::Chargement(id, en_cours, url) => {
                // L'onglet a pu être fermé entre-temps.
                if let Some(position) = self.position(id) {
                    self.onglets[position].chargement = en_cours;
                    self.actualiser_barre()?;
                    if position == self.actif {
                        self.barre.evaluate_script(&format!(
                            "afficherAdresse({}); chargement({en_cours})",
                            json(&url)
                        ))?;
                    }
                }
            }
            Action::Titre(id, titre) => {
                if let Some(position) = self.position(id) {
                    self.onglets[position].titre = titre;
                    self.actualiser_barre()?;
                }
            }
            Action::NouvelleFenetre(url) => {
                if est_web(&url) {
                    self.nouvel_onglet(&url)?;
                }
            }
        }
        Ok(true)
    }
}

/// Crée la vue d'un onglet. Les pages web n'ont aucun accès aux commandes du navigateur.
fn creer_page(
    contexte: &mut WebContext,
    fenetre: &Window,
    envoi: &EventLoopProxy<Action>,
    id: u32,
    url: &str,
) -> wry::Result<WebView> {
    let envoi_chargement = envoi.clone();
    let envoi_titre = envoi.clone();
    let envoi_fenetre = envoi.clone();
    WebViewBuilder::with_web_context(contexte)
        .with_url(url)
        .with_bounds(zones(fenetre).1)
        .with_navigation_handler(|url| est_web(&url) || url == "about:blank")
        .with_on_page_load_handler(move |etape, url| {
            let en_cours = matches!(etape, PageLoadEvent::Started);
            let _ = envoi_chargement.send_event(Action::Chargement(id, en_cours, url));
        })
        .with_document_title_changed_handler(move |titre| {
            let _ = envoi_titre.send_event(Action::Titre(id, titre));
        })
        // Les liens "nouvelle fenêtre" s'ouvrent dans un nouvel onglet.
        .with_new_window_req_handler(move |url| {
            let _ = envoi_fenetre.send_event(Action::NouvelleFenetre(url));
            false
        })
        .build_as_child(fenetre)
}

fn themes(theme: Theme) -> (Option<tao::window::Theme>, wry::Theme) {
    match theme {
        Theme::Auto => (None, wry::Theme::Auto),
        Theme::Clair => (Some(tao::window::Theme::Light), wry::Theme::Light),
        Theme::Sombre => (Some(tao::window::Theme::Dark), wry::Theme::Dark),
    }
}

fn appliquer_a_la_page(vue: &WebView, parametres: &Parametres) -> wry::Result<()> {
    vue.set_theme(themes(parametres.theme).1)?;
    vue.zoom(f64::from(parametres.zoom) / 100.0)
}

/// La sérialisation JSON empêche un texte (un titre de page, par exemple) d'injecter du script.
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
        // Les onglets occupent la barre de titre ; l'ombre garde les bords redimensionnables.
        .with_decorations(false)
        .with_undecorated_shadow(true)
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

    let envoi_reglages = boucle.create_proxy();
    let reglages = WebViewBuilder::with_web_context(&mut contexte)
        .with_html(include_str!("parametres.html").replace("/*STYLE*/", STYLE))
        .with_bounds(zone_page)
        .with_visible(false)
        .with_ipc_handler(move |requete: Request<String>| {
            let _ = envoi_reglages.send_event(Action::Reglages(requete.into_body()));
        })
        .build_as_child(&fenetre)?;

    let accueil = adresse::accueil(&parametres);
    let mut navigateur = Navigateur {
        barre,
        onglets: Vec::new(),
        actif: 0,
        prochain_id: 1,
        reglages,
        contexte,
        fenetre,
        envoi: boucle.create_proxy(),
        parametres,
        fichier,
        reglages_ouverts: false,
    };
    navigateur.nouvel_onglet(&accueil)?;

    boucle.run(move |evenement, _, controle| {
        *controle = ControlFlow::Wait;
        let resultat = match evenement {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => Ok(false),
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                navigateur.redimensionner().map(|_| true)
            }
            Event::UserEvent(action) => navigateur.traiter(action),
            _ => Ok(true),
        };
        match resultat {
            Ok(true) => {}
            Ok(false) => *controle = ControlFlow::Exit,
            Err(erreur) => eprintln!("Erreur : {erreur}"),
        }
    })
}
