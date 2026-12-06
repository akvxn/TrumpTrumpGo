# <img src="assets/icone.png" width="32" alt=""> TrumpTrumpGo

Un petit navigateur web open source écrit en Rust, avec **DuckDuckGo** comme moteur de recherche.
Projet indépendant et parodique, sans lien avec DuckDuckGo ni avec Donald Trump.
Le logo est une caricature originale.

## Installation (Windows 10 ou 11)

Il n'y a pas encore de programme prêt à télécharger : il faut le compiler une fois (10 à 15 minutes).

1. Installer [Rust](https://rustup.rs/) puis les « Build Tools » de Visual Studio (charge « Développement Desktop en C++ »).
   Redémarrer le terminal après l'installation.
2. Télécharger le projet : [Git](https://git-scm.com/download/win), ou le bouton vert « Code » puis « Download ZIP » sur GitHub.
3. Dans le dossier du projet :

```powershell
powershell -ExecutionPolicy Bypass -File .\construire.ps1
```

4. Lancer `dist\TrumpTrumpGo.exe` par double-clic. Si Windows SmartScreen avertit, « Informations complémentaires » puis « Exécuter quand même » (le programme n'est pas signé).

Avec [Firefox](https://www.mozilla.org/firefox/) installé, TrumpTrumpGo utilise le moteur Gecko (premier lancement plus long : copie d'environ 360 Mo).
Sans Firefox, il utilise le navigateur intégré (WebView2, déjà présent sur Windows 10 et 11).

Si le programme ne se lance pas, ouvrir une issue sur GitHub en joignant `%LOCALAPPDATA%\TrumpTrumpGo\erreur.txt` s'il existe.
## Fonctions

- Barre d'adresse : une adresse s'ouvre directement, tout autre texte est recherché sur DuckDuckGo
- Précédent, suivant, recharger, accueil
- Onglets intégrés à la barre de titre : bouton « + » pour en ouvrir, croix ou clic molette pour fermer ; les liens
  « nouvelle fenêtre » s'ouvrent dans un nouvel onglet. Fermer le dernier onglet quitte le navigateur
- Après une connexion, un bandeau propose d'enregistrer le mot de passe ; sur un site connu,
  il propose de remplir le formulaire. Rien n'est rempli sans clic, et seulement sur le même
  site en HTTPS. Les connexions en deux étapes ou dans un cadre intégré peuvent ne pas être détectées
- Coffre à mots de passe local : ajout, copie, import du CSV de Chrome, Edge ou Firefox.
  Chiffré avec la protection des données de Windows (DPAPI), sans mot de passe maître :
  tout programme ou personne utilisant votre session Windows peut y accéder. Code non audité
- Interface moderne, thème clair ou sombre, couleur au choix
- Paramètres : zoom, page d'accueil, filtre adulte, région des résultats, effacement des données

Les réglages sont enregistrés dans `%APPDATA%\TrumpTrumpGo`, les cookies et le cache dans
`%LOCALAPPDATA%\TrumpTrumpGo`.

## Moteurs

- **Par défaut : Gecko.** Au premier lancement, `TrumpTrumpGo.exe` fait une copie privée du Firefox installé
  (environ 360 Mo, dans `%LOCALAPPDATA%\Programs\TrumpTrumpGo`), la renomme « TrumpTrumpGo » (nom, titre des
  fenêtres, icône) et la lance avec un profil séparé (`ProfilFirefox`), réglé pour la mémoire, la vitesse et
  la confidentialité (voir `src/gecko.rs`). Elle est refaite quand Firefox est mis à jour : garde donc ton
  Firefox à jour. Il n'y a aucun doublon avec ton Firefox habituel, qui n'est pas touché.
  Firefox n'est pas affilié à ce projet : seul le nom affiché est changé, pas le code du moteur. Firefox sait importer tes données
  depuis Chrome, Edge ou Safari (menu Fichier, puis Importer).
- **Sans Firefox, ou si Gecko échoue : navigateur intégré.** TrumpTrumpGo passe tout seul sur son navigateur
  Rust (WebView2), sans rien demander. La raison de l'échec est notée dans `%LOCALAPPDATA%\TrumpTrumpGo\erreur.txt`.
- **Option : `TrumpTrumpGo.exe --webview2`.** Navigateur Rust avec onglets, coffre-fort et autoremplissage,
  basé sur le moteur du système (Chromium/WebView2). Mesuré sur un PC de test, il est plus léger
  (311 Mo contre 563 Mo avec 5 onglets) et plus rapide au démarrage que Gecko.

Dans le mode `--webview2`, l'affichage des pages passe par les bibliothèques [wry](https://github.com/tauri-apps/wry) et [tao](https://github.com/tauri-apps/tao).

## Compiler sous Windows

Il faut :

1. [Rust](https://rustup.rs/)
2. Les « Build Tools » de Visual Studio, avec la charge « Développement Desktop en C++ »
3. WebView2 (déjà présent sur la plupart des PC Windows 10 et 11)

```powershell
cargo run --release
```

## Créer l'exécutable Windows

```powershell
powershell -ExecutionPolicy Bypass -File .\construire.ps1
```

Le programme est créé dans `dist\TrumpTrumpGo.exe` ; un double-clic le lance.
L'icône peut être redessinée avec `assets\creer-icone.ps1`.
L'exécutable n'est pas signé : sur un autre PC, Windows SmartScreen peut afficher un avertissement.

## Première publication sur GitHub

Il faut [Git](https://git-scm.com/download/win) et un compte GitHub.

Le dépôt officiel est <https://github.com/akvxn/TrumpTrumpGo>. Pour publier une copie ailleurs :

1. Sur github.com, créer un dépôt **vide** (sans README ni licence).
2. Dans le dossier du projet, en remplaçant l'adresse par celle de ce dépôt :

```powershell
git init -b main
```

```powershell
git remote add origin https://github.com/akvxn/TrumpTrumpGo.git
```

```powershell
.\publier.ps1 "Premiere version"
```

Au premier envoi, Git ouvre une fenêtre pour vous connecter à GitHub.
Si Git demande votre identité, configurez `git config --global user.name` et `user.email`
(GitHub propose une adresse `noreply` pour ne pas publier la vôtre).

## Publier chaque mise à jour

```powershell
.\publier.ps1 "Description de la mise a jour"
```

Le script lance les tests, crée le commit et l'envoie sur GitHub. Il s'arrête si une étape échoue.

Si PowerShell bloque le script :

```powershell
powershell -ExecutionPolicy Bypass -File .\publier.ps1 "Description de la mise a jour"
```

## Contributeurs

- [akvxn](https://github.com/akvxn)
- Claude (IA d'Anthropic) : aide à l'écriture du code et de la documentation

## Licence

[MIT](LICENSE)

## Son de démarrage

Un court son est joué une fois, sur la sortie audio par défaut de Windows, quand la fenêtre s'affiche (`assets/demarrage.mp3`, intégré à l'exécutable).
Pour le remplacer, déposer un `demarrage.mp3` à côté de l'exécutable ou dans `%APPDATA%\TrumpTrumpGo`. Le journal de lecture est dans `son.txt` (même dossier).
