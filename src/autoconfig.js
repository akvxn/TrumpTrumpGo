// TrumpTrumpGo : thèmes Clair / Sombre / Noir et bouton de bascule dans la barre d'outils.
try {
  const S = typeof Services !== "undefined"
    ? Services
    : ChromeUtils.importESModule("resource://gre/modules/Services.sys.mjs").Services;
  const THEMES = ["clair", "sombre", "noir"];

  const courant = () => {
    let nom = "sombre";
    try { nom = S.prefs.getStringPref("ttg.theme", "sombre"); } catch (e) {}
    return THEMES.includes(nom) ? nom : "sombre";
  };

  const appliquer = nom => {
    const clair = nom === "clair" ? 1 : 0;
    S.prefs.setIntPref("browser.theme.toolbar-theme", clair);
    S.prefs.setIntPref("browser.theme.content-theme", clair);
    S.prefs.setIntPref("layout.css.prefers-color-scheme.content-override", clair);
    S.prefs.setIntPref("ui.prefersReducedTransparency", nom === "noir" ? 1 : 0);
    // Thème Firefox uni (sans le dégradé du thème par défaut), clair ou sombre.
    try {
      const { AddonManager } = ChromeUtils.importESModule("resource://gre/modules/AddonManager.sys.mjs");
      AddonManager.getAddonByID(nom === "clair" ? "firefox-compact-light@mozilla.org" : "firefox-compact-dark@mozilla.org")
        .then(theme => { if (theme && !theme.isActive) theme.enable(); });
    } catch (e) {}
    for (const fenetre of S.wm.getEnumerator("navigator:browser")) {
      fenetre.document.documentElement.setAttribute("ttg-theme", nom);
      const bouton = fenetre.document.getElementById("ttg-theme");
      if (bouton) bouton.setAttribute("tooltiptext", "Thème : " + nom + " (cliquer pour changer)");
    }
  };

  const ajouterBouton = fenetre => {
    const doc = fenetre.document;
    if (doc.getElementById("ttg-theme")) return;
    const bouton = doc.createXULElement("toolbarbutton");
    bouton.id = "ttg-theme";
    bouton.className = "toolbarbutton-1 chromeclass-toolbar-additional";
    bouton.addEventListener("command", () => {
      const suivant = THEMES[(THEMES.indexOf(courant()) + 1) % THEMES.length];
      S.prefs.setStringPref("ttg.theme", suivant);
      appliquer(suivant);
    });
    const cible = doc.getElementById("nav-bar-customization-target") || doc.getElementById("nav-bar");
    cible.appendChild(bouton);
  };

  // Les onglets laissés de côté plus de 3 minutes sont déchargés : leur mémoire est rendue (ils se rechargent au clic).
  const INACTIF_MS = 3 * 60 * 1000;
  const endormir = fenetre => {
    try {
      const maintenant = Date.now();
      for (const onglet of fenetre.gBrowser.tabs) {
        if (onglet.selected || onglet.pinned || onglet.hasAttribute("pending") || onglet.hasAttribute("busy")) continue;
        if (onglet.hasAttribute("soundplaying") || onglet.hasAttribute("muted")) continue;
        if (maintenant - (onglet.lastAccessed || maintenant) > INACTIF_MS) fenetre.gBrowser.discardBrowser(onglet, true);
      }
    } catch (e) {}
  };

  S.obs.addObserver({
    observe(fenetre) {
      fenetre.setInterval(() => endormir(fenetre), 60 * 1000);
      ajouterBouton(fenetre);
      appliquer(courant());
    },
  }, "browser-delayed-startup-finished");
} catch (e) {
  // Sans ce script le navigateur fonctionne quand même, avec le thème de Windows.
}
