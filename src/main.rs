// Pas de fenêtre de console derrière le navigateur en version finale.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod adresse;

use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::{Window, WindowBuilder},
};
use wry::{http::Request, PageLoadEvent, Rect, WebViewBuilder};

const HAUTEUR_BARRE: f64 = 48.0;
const NOM: &str = "Trumptrumpgo";

enum Action {
    Commande(String),
    PageChargee(String),
    Titre(String),
    NouvelleFenetre(String),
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let boucle = EventLoopBuilder::<Action>::with_user_event().build();
    let fenetre = WindowBuilder::new()
        .with_title(NOM)
        .with_inner_size(LogicalSize::new(1200.0, 800.0))
        .build(&boucle)?;
    let (zone_barre, zone_page) = zones(&fenetre);

    // Seule la barre d'outils peut envoyer des commandes à Rust.
    let envoi = boucle.create_proxy();
    let barre = WebViewBuilder::new()
        .with_html(include_str!("barre.html"))
        .with_bounds(zone_barre)
        .with_ipc_handler(move |requete: Request<String>| {
            let _ = envoi.send_event(Action::Commande(requete.into_body()));
        })
        .build_as_child(&fenetre)?;

    let envoi_chargement = boucle.create_proxy();
    let envoi_titre = boucle.create_proxy();
    let envoi_fenetre = boucle.create_proxy();
    let page = WebViewBuilder::new()
        .with_url(adresse::ACCUEIL)
        .with_bounds(zone_page)
        .with_navigation_handler(|url| {
            url.starts_with("https://") || url.starts_with("http://") || url == "about:blank"
        })
        .with_on_page_load_handler(move |etape, url| {
            if matches!(etape, PageLoadEvent::Started | PageLoadEvent::Finished) {
                let _ = envoi_chargement.send_event(Action::PageChargee(url));
            }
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

    boucle.run(move |evenement, _, controle| {
        *controle = ControlFlow::Wait;
        let resultat = match evenement {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *controle = ControlFlow::Exit;
                Ok(())
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                let (zone_barre, zone_page) = zones(&fenetre);
                barre.set_bounds(zone_barre).and_then(|_| page.set_bounds(zone_page))
            }
            Event::UserEvent(Action::Commande(commande)) => match commande.as_str() {
                "retour" => page.evaluate_script("history.back()"),
                "avance" => page.evaluate_script("history.forward()"),
                "recharger" => page.evaluate_script("location.reload()"),
                "accueil" => page.load_url(adresse::ACCUEIL),
                autre => match autre.strip_prefix("aller:") {
                    Some(saisie) => page.load_url(&adresse::resoudre(saisie)),
                    None => Ok(()),
                },
            },
            Event::UserEvent(Action::PageChargee(url)) => {
                // La sérialisation JSON empêche une URL d'injecter du script.
                let texte = serde_json::Value::String(url).to_string();
                barre.evaluate_script(&format!("afficherAdresse({texte})"))
            }
            Event::UserEvent(Action::Titre(titre)) => {
                fenetre.set_title(&format!("{titre} - {NOM}"));
                Ok(())
            }
            Event::UserEvent(Action::NouvelleFenetre(url)) => {
                if url.starts_with("https://") || url.starts_with("http://") {
                    page.load_url(&url)
                } else {
                    Ok(())
                }
            }
            _ => Ok(()),
        };
        if let Err(erreur) = resultat {
            eprintln!("Erreur : {erreur}");
        }
    })
}
