// Donne à l'exécutable du moteur l'identité de TrumpTrumpGo : icône et fiche de version
// (nom affiché dans le Gestionnaire des tâches, propriétés du fichier). On copie celles de ce programme.

use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;

use windows_sys::core::PCWSTR;
use windows_sys::Win32::Foundation::{FreeLibrary, BOOL, FALSE, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{
    BeginUpdateResourceW, EndUpdateResourceW, EnumResourceLanguagesW, EnumResourceNamesW, FindResourceExW,
    GetModuleHandleW, LoadLibraryExW, LoadResource, LockResource, SizeofResource,
    UpdateResourceW, LOAD_LIBRARY_AS_DATAFILE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{RT_GROUP_ICON, RT_ICON, RT_VERSION};

#[derive(Clone)]
enum Nom {
    Id(u16),
    Texte(Vec<u16>),
}

impl Nom {
    fn pointeur(&self) -> PCWSTR {
        match self {
            Nom::Id(id) => *id as usize as PCWSTR,
            Nom::Texte(texte) => texte.as_ptr(),
        }
    }
}

unsafe fn vers_nom(pointeur: PCWSTR) -> Nom {
    if (pointeur as usize) >> 16 == 0 {
        return Nom::Id(pointeur as usize as u16);
    }
    let mut texte = Vec::new();
    let mut courant = pointeur;
    while *courant != 0 {
        texte.push(*courant);
        courant = courant.add(1);
    }
    texte.push(0);
    Nom::Texte(texte)
}

unsafe extern "system" fn rappel_noms(_: HMODULE, _: PCWSTR, nom: PCWSTR, parametre: isize) -> BOOL {
    (*(parametre as *mut Vec<Nom>)).push(vers_nom(nom));
    1
}

unsafe extern "system" fn rappel_langues(_: HMODULE, _: PCWSTR, _: PCWSTR, langue: u16, parametre: isize) -> BOOL {
    (*(parametre as *mut Vec<u16>)).push(langue);
    1
}

/// Toutes les ressources d'un type, avec leur nom et leur langue.
unsafe fn lister(module: HMODULE, genre: PCWSTR) -> Vec<(Nom, u16)> {
    let mut noms: Vec<Nom> = Vec::new();
    EnumResourceNamesW(module, genre, Some(rappel_noms), &mut noms as *mut _ as isize);
    let mut resultat = Vec::new();
    for nom in noms {
        let mut langues: Vec<u16> = Vec::new();
        EnumResourceLanguagesW(module, genre, nom.pointeur(), Some(rappel_langues), &mut langues as *mut _ as isize);
        for langue in langues {
            resultat.push((nom.clone(), langue));
        }
    }
    resultat
}

fn chemin_windows(chemin: &Path) -> Vec<u16> {
    chemin.as_os_str().encode_wide().chain(Some(0)).collect()
}

/// Remplace l'icône et la fiche de version de `cible` par celles de l'exécutable en cours.
pub fn copier_identite(cible: &Path) -> Result<(), String> {
    let genres = [RT_ICON, RT_GROUP_ICON, RT_VERSION];
    unsafe {
        // 1. Ce qu'on veut écrire : les ressources de ce programme.
        let source = GetModuleHandleW(std::ptr::null());
        let mut a_ecrire: Vec<(PCWSTR, Nom, u16, Vec<u8>)> = Vec::new();
        for genre in genres {
            for (nom, langue) in lister(source, genre) {
                let trouve = FindResourceExW(source, genre, nom.pointeur(), langue);
                if trouve.is_null() {
                    continue;
                }
                let chargee = LoadResource(source, trouve);
                let taille = SizeofResource(source, trouve) as usize;
                let donnees = LockResource(chargee) as *const u8;
                if donnees.is_null() || taille == 0 {
                    continue;
                }
                a_ecrire.push((genre, nom, langue, std::slice::from_raw_parts(donnees, taille).to_vec()));
            }
        }
        let groupe = a_ecrire
            .iter()
            .find(|(genre, ..)| *genre == RT_GROUP_ICON)
            .map(|(_, _, _, donnees)| donnees.clone())
            .ok_or("Icône TrumpTrumpGo introuvable dans l'exécutable")?;

        // 2. Ce qui existe dans le moteur et doit disparaître.
        let chemin = chemin_windows(cible);
        let module = LoadLibraryExW(chemin.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_AS_DATAFILE);
        if module.is_null() {
            return Err("Moteur illisible pour changer son icône".into());
        }
        let existantes: Vec<(PCWSTR, Vec<(Nom, u16)>)> = genres.iter().map(|&g| (g, lister(module, g))).collect();
        FreeLibrary(module);

        // 3. Remplacement.
        let mise_a_jour = BeginUpdateResourceW(chemin.as_ptr(), FALSE);
        if mise_a_jour.is_null() {
            return Err("Moteur verrouillé : impossible de changer son icône".into());
        }
        for (genre, liste) in &existantes {
            for (nom, langue) in liste {
                UpdateResourceW(mise_a_jour, *genre, nom.pointeur(), *langue, std::ptr::null::<c_void>(), 0);
            }
        }
        for (genre, nom, langue, donnees) in &a_ecrire {
            UpdateResourceW(mise_a_jour, *genre, nom.pointeur(), *langue, donnees.as_ptr() as *const c_void, donnees.len() as u32);
        }
        // Les anciens noms de groupes d'icônes (ceux que le moteur cherche) reçoivent aussi notre icône.
        for (genre, liste) in &existantes {
            if *genre == RT_GROUP_ICON {
                for (nom, langue) in liste {
                    UpdateResourceW(mise_a_jour, *genre, nom.pointeur(), *langue, groupe.as_ptr() as *const c_void, groupe.len() as u32);
                }
            }
        }
        if EndUpdateResourceW(mise_a_jour, FALSE) == 0 {
            return Err("Écriture de l'icône du moteur impossible".into());
        }
    }
    Ok(())
}
