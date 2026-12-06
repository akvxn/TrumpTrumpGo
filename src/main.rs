// Pas de fenêtre de console derrière le navigateur en version finale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adresse;
mod coffre;
mod gecko;
mod onglets;
mod parametres;
mod ressources;

use std::path::PathBuf;

use arboard::SetExtWindows;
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

use coffre::{Bilan, Coffre, Situation};
use onglets::{Compte, Onglet, Resume, Saisie};
use parametres::{Parametres, Theme};

/// Barre de titre (onglets et boutons de fenêtre) et barre d'outils.
const HAUTEUR_BARRE: f64 = 98.0;
/// Bandeau des mots de passe, affiché seulement au besoin.
const HAUTEUR_BANDEAU: f64 = 44.0;
const REMPLIR: &str = include_str!("remplir.js");
const NOM: &str = "TrumpTrumpGo";
const STYLE: &str = include_str!("theme.css");

enum Action {
    Barre(String),
    Reglages(String),
    Coffre(String),
    /// Message d'une page web : onglet, adresse réelle de la page, contenu.
    Page(u32, String, String),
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

/// Messages envoyés par la page du coffre.
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum Demande {
    Pret,
    Ajouter { site: String, utilisateur: String, mot_de_passe: String },
    Supprimer { id: u32 },
    Copier { id: u32, mdp: bool },
    Importer { contenu: String },
    Fermer,
}

/// Seuls messages qu'une page web peut envoyer.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum MessagePage {
    Champ { present: bool },
    Saisie { utilisateur: String, mot_de_passe: String },
}

/// Contenu du bandeau.
#[derive(serde::Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Bandeau<'a> {
    Enregistrer { site: &'a str, utilisateur: &'a str, maj: bool },
    Remplir { comptes: &'a [Compte] },
}

/// Page interne affichée à la place de l'onglet.
#[derive(Clone, Copy, PartialEq)]
enum Panneau {
    Reglages,
    Coffre,
}

struct Navigateur {
    barre: WebView,
    onglets: Vec<Onglet>,
    actif: usize,
    prochain_id: u32,
    // Pages internes créées à l'ouverture et détruites à la fermeture : un processus de moins.
    reglages: Option<WebView>,
    vue_coffre: Option<WebView>,
    // Le contexte et la fenêtre sont déclarés après les vues, pour être détruits après elles.
    contexte: WebContext,
    fenetre: Window,
    envoi: EventLoopProxy<Action>,
    parametres: Parametres,
    fichier: PathBuf,
    fichier_coffre: PathBuf,
    panneau: Option<Panneau>,
    hauteur_barre: f64,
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
        self.onglets.push(Onglet {
            id,
            vue,
            titre: String::new(),
            chargement: true,
            comptes: Vec::new(),
            saisie: None,
        });
        self.activer(self.onglets.len() - 1)
    }

    fn activer(&mut self, position: usize) -> wry::Result<()> {
        self.actif = position;
        if self.panneau.is_some() {
            self.afficher_panneau(None)?;
        }
        for (i, onglet) in self.onglets.iter().enumerate() {
            onglet.vue.set_visible(i == position)?;
        }
        self.page().focus()?;
        self.regler_memoire()?;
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
        if self.panneau.is_some() {
            self.actif = suivant;
            self.actualiser_barre()?;
        } else {
            self.activer(suivant)?;
        }
        Ok(true)
    }

    /// Redessine les onglets, l'adresse et le titre de la fenêtre.
    fn actualiser_barre(&mut self) -> wry::Result<()> {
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
        ))?;
        self.actualiser_bandeau()
    }

    /// Affiche ou masque le bandeau des mots de passe pour l'onglet actif.
    fn actualiser_bandeau(&mut self) -> wry::Result<()> {
        let onglet = &self.onglets[self.actif];
        let bandeau = if self.panneau.is_some() {
            None
        } else if let Some(s) = &onglet.saisie {
            Some(Bandeau::Enregistrer {
                site: &s.origine,
                utilisateur: &s.utilisateur,
                maj: s.mise_a_jour,
            })
        } else if !onglet.comptes.is_empty() {
            Some(Bandeau::Remplir { comptes: &onglet.comptes })
        } else {
            None
        };
        let hauteur = HAUTEUR_BARRE + if bandeau.is_some() { HAUTEUR_BANDEAU } else { 0.0 };
        let script = format!("afficherBandeau({})", json(&bandeau));
        if hauteur != self.hauteur_barre {
            self.hauteur_barre = hauteur;
            self.redimensionner()?;
        }
        self.barre.evaluate_script(&script)
    }

    fn comptes_pour(&self, origine: &str) -> Vec<Compte> {
        let Ok(coffre) = Coffre::ouvrir(self.fichier_coffre.clone()) else {
            return Vec::new();
        };
        coffre
            .correspondants(origine)
            .into_iter()
            .map(|e| Compte { id: e.id, utilisateur: e.utilisateur.clone() })
            .collect()
    }

    /// Une page ne peut que signaler un formulaire : rien ne lui est renvoyé sans clic.
    fn message_page(&mut self, id: u32, adresse: &str, texte: &str) -> wry::Result<()> {
        let (Some(position), Some(origine), Ok(message)) = (
            self.position(id),
            coffre::origine_page(adresse),
            serde_json::from_str::<MessagePage>(texte),
        ) else {
            return Ok(());
        };
        match message {
            MessagePage::Champ { present } => {
                self.onglets[position].comptes =
                    if present { self.comptes_pour(&origine) } else { Vec::new() };
            }
            MessagePage::Saisie { utilisateur, mot_de_passe } => {
                let Ok(coffre) = Coffre::ouvrir(self.fichier_coffre.clone()) else {
                    return Ok(());
                };
                let situation = coffre.situation(&origine, &utilisateur, &mot_de_passe);
                self.onglets[position].saisie = (!mot_de_passe.is_empty()
                    && situation != Situation::Connu)
                    .then(|| Saisie {
                        mise_a_jour: situation != Situation::Nouveau,
                        origine,
                        utilisateur,
                        mot_de_passe,
                    });
            }
        }
        self.actualiser_bandeau()
    }

    fn enregistrer_saisie(&mut self) -> wry::Result<()> {
        let Some(saisie) = self.onglets[self.actif].saisie.take() else {
            return Ok(());
        };
        let resultat = Coffre::ouvrir(self.fichier_coffre.clone()).and_then(|mut c| {
            c.enregistrer_saisie(&saisie.origine, &saisie.utilisateur, &saisie.mot_de_passe)
        });
        if resultat.is_err() {
            // La proposition reste affichée pour pouvoir réessayer.
            self.onglets[self.actif].saisie = Some(saisie);
            self.actualiser_bandeau()?;
            return self.barre.evaluate_script("echecEnregistrement()");
        }
        self.actualiser_bandeau()
    }

    /// Remplit la page affichée, seulement si le compte appartient bien à son adresse.
    fn remplir(&self, id: u32) -> wry::Result<()> {
        let Some(origine) = coffre::origine_page(&self.page().url()?) else {
            return Ok(());
        };
        let Ok(coffre) = Coffre::ouvrir(self.fichier_coffre.clone()) else {
            return Ok(());
        };
        let Some(e) = coffre.correspondants(&origine).into_iter().find(|e| e.id == id) else {
            return Ok(());
        };
        self.page().evaluate_script(&format!(
            "{REMPLIR}({}, {}, {})",
            json(&origine),
            json(&e.utilisateur),
            json(&e.mot_de_passe)
        ))
    }

    fn redimensionner(&self) -> wry::Result<()> {
        let (zone_barre, zone_page) = zones(&self.fenetre, self.hauteur_barre);
        self.barre.set_bounds(zone_barre)?;
        for onglet in &self.onglets {
            onglet.vue.set_bounds(zone_page)?;
        }
        for vue in [&self.reglages, &self.vue_coffre].into_iter().flatten() {
            vue.set_bounds(zone_page)?;
        }
        self.signaler_agrandissement()
    }

    /// Met à jour l'icône du bouton agrandir / restaurer.
    fn signaler_agrandissement(&self) -> wry::Result<()> {
        self.barre
            .evaluate_script(&format!("fenetreAgrandie({})", self.fenetre.is_maximized()))
    }

    fn afficher_panneau(&mut self, panneau: Option<Panneau>) -> wry::Result<()> {
        self.panneau = panneau;
        if panneau != Some(Panneau::Reglages) {
            self.reglages = None;
        }
        if panneau != Some(Panneau::Coffre) {
            self.vue_coffre = None;
        }
        if let Some(panneau) = panneau {
            // La page se remplit d'elle-même en signalant qu'elle est prête.
            self.creer_panneau(panneau)?;
        }
        self.page().set_visible(panneau.is_none())?;
        self.regler_memoire()?;
        self.barre.evaluate_script(&format!(
            "panneauOuvert('parametres', {}); panneauOuvert('coffre', {})",
            panneau == Some(Panneau::Reglages),
            panneau == Some(Panneau::Coffre)
        ))?;
        self.actualiser_bandeau()
    }

    fn creer_panneau(&mut self, panneau: Panneau) -> wry::Result<()> {
        let zone = zones(&self.fenetre, self.hauteur_barre).1;
        let envoi = self.envoi.clone();
        match panneau {
            Panneau::Reglages if self.reglages.is_none() => {
                let vue = WebViewBuilder::with_web_context(&mut self.contexte)
                    .with_html(include_str!("parametres.html").replace("/*STYLE*/", STYLE))
                    .with_bounds(zone)
                    .with_ipc_handler(move |requete: Request<String>| {
                        let _ = envoi.send_event(Action::Reglages(requete.into_body()));
                    })
                    .build_as_child(&self.fenetre)?;
                vue.focus()?;
                self.reglages = Some(vue);
            }
            Panneau::Coffre if self.vue_coffre.is_none() => {
                let vue = WebViewBuilder::with_web_context(&mut self.contexte)
                    .with_html(include_str!("coffre.html").replace("/*STYLE*/", STYLE))
                    .with_bounds(zone)
                    .with_ipc_handler(move |requete: Request<String>| {
                        let _ = envoi.send_event(Action::Coffre(requete.into_body()));
                    })
                    .build_as_child(&self.fenetre)?;
                vue.focus()?;
                self.vue_coffre = Some(vue);
            }
            _ => {}
        }
        Ok(())
    }

    /// Les onglets cachés passent en mode économe : Windows peut libérer leur mémoire.
    fn regler_memoire(&self) -> wry::Result<()> {
        for (i, onglet) in self.onglets.iter().enumerate() {
            let visible = i == self.actif && self.panneau.is_none();
            onglet.vue.set_memory_usage_level(if visible {
                wry::MemoryUsageLevel::Normal
            } else {
                wry::MemoryUsageLevel::Low
            })?;
        }
        Ok(())
    }

    fn script_reglages(&self, js: &str) -> wry::Result<()> {
        self.reglages.as_ref().map_or(Ok(()), |vue| vue.evaluate_script(js))
    }

    fn script_coffre(&self, js: &str) -> wry::Result<()> {
        self.vue_coffre.as_ref().map_or(Ok(()), |vue| vue.evaluate_script(js))
    }

    fn basculer(&mut self, panneau: Panneau) -> wry::Result<()> {
        let ouvrir = (self.panneau != Some(panneau)).then_some(panneau);
        self.afficher_panneau(ouvrir)
    }

    /// Le coffre est relu à chaque fois : rien ne reste déchiffré en mémoire.
    fn actualiser_coffre(&self) -> wry::Result<()> {
        match Coffre::ouvrir(self.fichier_coffre.clone()) {
            Ok(coffre) => self.script_coffre(&format!("remplir({})", json(&coffre.apercus()))),
            Err(erreur) => self.message_coffre(&format!("Coffre illisible : {erreur}")),
        }
    }

    fn message_coffre(&self, texte: &str) -> wry::Result<()> {
        self.script_coffre(&format!("message({})", json(texte)))
    }

    fn commande_coffre(&mut self, texte: &str) -> wry::Result<()> {
        // Le message reçu peut contenir des mots de passe : il n'est jamais journalisé.
        let Ok(demande) = serde_json::from_str::<Demande>(texte) else {
            return Ok(());
        };
        match demande {
            Demande::Pret => {
                self.appliquer_parametres()?;
                return self.actualiser_coffre();
            }
            Demande::Fermer => return self.afficher_panneau(None),
            _ => {}
        }
        let resultat = Coffre::ouvrir(self.fichier_coffre.clone()).and_then(|mut coffre| {
            Ok(match demande {
                Demande::Ajouter { site, utilisateur, mot_de_passe } => {
                    let bilan = coffre.ajouter(&site, &utilisateur, &mot_de_passe)?;
                    (resume(&bilan), true)
                }
                Demande::Importer { contenu } => (resume(&coffre.importer(&contenu)?), false),
                Demande::Supprimer { id } => {
                    coffre.supprimer(id)?;
                    ("Supprimé.".to_string(), false)
                }
                Demande::Copier { id, mdp } => {
                    let Some(entree) = coffre.trouver(id) else {
                        return Ok(("Entrée introuvable.".to_string(), false));
                    };
                    let valeur = if mdp { &entree.mot_de_passe } else { &entree.utilisateur };
                    copier(valeur, mdp).map_err(std::io::Error::other)?;
                    let texte = if mdp {
                        "Mot de passe copié, effacé du presse-papiers dans 30 secondes."
                    } else {
                        "Identifiant copié."
                    };
                    (texte.to_string(), false)
                }
                Demande::Pret | Demande::Fermer => (String::new(), false),
            })
        });
        self.actualiser_coffre()?;
        match resultat {
            Ok((texte, vider)) => {
                if vider {
                    self.script_coffre("viderAjout()")?;
                }
                self.message_coffre(&texte)
            }
            Err(erreur) => self.message_coffre(&format!("Échec : {erreur}")),
        }
    }
    fn appliquer_parametres(&self) -> wry::Result<()> {
        let (theme_fenetre, theme_web) = themes(self.parametres.theme);
        self.fenetre.set_theme(theme_fenetre);
        let script = format!("appliquer({})", json(&self.parametres));
        for vue in [Some(&self.barre), self.reglages.as_ref(), self.vue_coffre.as_ref()]
            .into_iter()
            .flatten()
        {
            vue.set_theme(theme_web)?;
            vue.evaluate_script(&script)?;
        }
        for onglet in &self.onglets {
            appliquer_a_la_page(&onglet.vue, &self.parametres)?;
        }
        Ok(())
    }

    fn aller(&mut self, url: &str) -> wry::Result<()> {
        if self.panneau.is_some() {
            self.afficher_panneau(None)?;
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
            "parametres" => self.basculer(Panneau::Reglages)?,
            "coffre" => self.basculer(Panneau::Coffre)?,
            "aller" => self.aller(&adresse::resoudre(valeur, &self.parametres))?,
            "enregistrer" => self.enregistrer_saisie()?,
            "ignorer" => {
                let onglet = &mut self.onglets[self.actif];
                if onglet.saisie.take().is_none() {
                    onglet.comptes.clear();
                }
                self.actualiser_bandeau()?;
            }
            "remplir" => {
                if let Ok(id) = valeur.parse() {
                    self.remplir(id)?;
                }
            }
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
            Ok(Message::Pret) => {
                self.appliquer_parametres()?;
                self.script_reglages(&format!("remplir({})", json(&self.parametres)))
            }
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
                self.script_reglages(&format!("confirmerEnregistrement({reussi})"))
            }
            Ok(Message::Effacer) => {
                self.page().clear_all_browsing_data()?;
                self.script_reglages("confirmerEffacement()")
            }
            Ok(Message::Fermer) => self.afficher_panneau(None),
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
            Action::Coffre(demande) => self.commande_coffre(&demande)?,
            Action::Page(id, adresse, texte) => self.message_page(id, &adresse, &texte)?,
            Action::Chargement(id, en_cours, url) => {
                // L'onglet a pu être fermé entre-temps.
                if let Some(position) = self.position(id) {
                    self.onglets[position].chargement = en_cours;
                    if en_cours {
                        self.onglets[position].comptes.clear();
                    }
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

fn resume(bilan: &Bilan) -> String {
    format!(
        "{} ajouté(s), {} mis à jour, {} ignoré(s).",
        bilan.ajoutes, bilan.modifies, bilan.ignores
    )
}

/// Copie sans passer par l'historique du presse-papiers ; un secret est effacé après 30 s.
fn copier(valeur: &str, secret: bool) -> Result<(), arboard::Error> {
    let mut presse_papiers = arboard::Clipboard::new()?;
    presse_papiers.set().exclude_from_history().exclude_from_cloud().text(valeur)?;
    if secret {
        let valeur = valeur.to_string();
        std::thread::spawn(move || {
            std::thread::sleep(std::time::Duration::from_secs(30));
            if let Ok(mut p) = arboard::Clipboard::new() {
                if p.get_text().is_ok_and(|actuel| actuel == valeur) {
                    let _ = p.clear();
                }
            }
        });
    }
    Ok(())
}

/// Crée la vue d'un onglet. Les pages web n'ont aucun accès aux commandes du navigateur :
/// leurs messages passent par un canal distinct, limité aux formulaires de connexion.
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
    let envoi_page = envoi.clone();
    WebViewBuilder::with_web_context(contexte)
        .with_url(url)
        .with_bounds(zones(fenetre, HAUTEUR_BARRE).1)
        .with_initialization_script(include_str!("formulaire.js"))
        .with_ipc_handler(move |requete: Request<String>| {
            if requete.body().len() <= 4096 {
                let adresse = requete.uri().to_string();
                let _ = envoi_page.send_event(Action::Page(id, adresse, requete.into_body()));
            }
        })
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

fn zones(fenetre: &Window, hauteur: f64) -> (Rect, Rect) {
    let taille: LogicalSize<f64> = fenetre.inner_size().to_logical(fenetre.scale_factor());
    let barre = Rect {
        position: LogicalPosition::new(0.0, 0.0).into(),
        size: LogicalSize::new(taille.width, hauteur).into(),
    };
    let page = Rect {
        position: LogicalPosition::new(0.0, hauteur).into(),
        size: LogicalSize::new(taille.width, (taille.height - hauteur).max(0.0)).into(),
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
    // Par défaut : moteur Gecko (copie de Firefox). Sans Firefox, ou avec `--webview2`, ou si Gecko échoue : navigateur intégré (WebView2).
    let gecko_voulu = !std::env::args().any(|argument| argument == "--webview2") && gecko::disponible();
    let son = gecko::jouer_demarrage(&dossier("APPDATA"), gecko_voulu);
    if gecko_voulu {
        if gecko::lancer(&dossier("LOCALAPPDATA"), son).is_ok() {
            return Ok(());
        }
        let _ = gecko::jouer_demarrage(&dossier("APPDATA"), false);
    }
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
    let zone_barre = zones(&fenetre, HAUTEUR_BARRE).0;

    // Seules nos pages internes peuvent envoyer des commandes à Rust.
    let envoi = boucle.create_proxy();
    let barre = WebViewBuilder::with_web_context(&mut contexte)
        .with_html(include_str!("barre.html").replace("/*STYLE*/", STYLE))
        .with_bounds(zone_barre)
        .with_ipc_handler(move |requete: Request<String>| {
            let _ = envoi.send_event(Action::Barre(requete.into_body()));
        })
        .build_as_child(&fenetre)?;

    let accueil = adresse::accueil(&parametres);
    let mut navigateur = Navigateur {
        barre,
        onglets: Vec::new(),
        actif: 0,
        prochain_id: 1,
        reglages: None,
        vue_coffre: None,
        contexte,
        fenetre,
        envoi: boucle.create_proxy(),
        parametres,
        fichier,
        fichier_coffre: dossier("APPDATA").join("coffre.bin"),
        panneau: None,
        hauteur_barre: HAUTEUR_BARRE,
    };
    // Adresses données en argument : une par onglet (sinon la page d'accueil).
    let adresses: Vec<String> = std::env::args().filter(|a| a.starts_with("https://") || a.starts_with("http://127.0.0.1")).collect();
    if adresses.is_empty() {
        navigateur.nouvel_onglet(&accueil)?;
    }
    for adresse in &adresses {
        navigateur.nouvel_onglet(adresse)?;
    }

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
