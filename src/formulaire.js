// Repère les formulaires de connexion. Ce script ne reçoit jamais le contenu du coffre.
(() => {
  if (window !== window.top) return;  // les cadres intégrés sont ignorés
  const envoyer = message => window.ipc.postMessage(JSON.stringify(message));
  const visible = champ => !champ.disabled && champ.getClientRects().length > 0;
  const motsDePasse = racine =>
    [...racine.querySelectorAll('input[type="password"]')].filter(visible);

  function identifiant(motDePasse) {
    const avant = [...(motDePasse.form || document).querySelectorAll("input")].filter(c =>
      ["text", "email", "tel"].includes(c.type) && visible(c) &&
      c.compareDocumentPosition(motDePasse) & Node.DOCUMENT_POSITION_FOLLOWING);
    return avant.find(c => c.autocomplete === "username") || avant.pop();
  }

  let present = false;
  function verifier() {
    const trouve = motsDePasse(document).length > 0;
    if (trouve !== present) envoyer({ type: "champ", present: present = trouve });
  }

  let dernier = "";
  function relever(racine) {
    const remplis = motsDePasse(racine).filter(c => c.value);
    if (!remplis.length) return;
    // Inscription ou changement : le dernier champ rempli porte le nouveau mot de passe.
    const motDePasse = remplis[remplis.length - 1].value;
    const utilisateur = identifiant(remplis[0])?.value || "";
    const cle = JSON.stringify([utilisateur, motDePasse]);
    if (cle === dernier) return;
    dernier = cle;
    envoyer({ type: "saisie", utilisateur, mot_de_passe: motDePasse });
  }

  document.addEventListener("submit", e => relever(e.target), true);
  document.addEventListener("keydown", e => {
    if (e.key === "Enter" && e.target.type === "password") relever(e.target.form || document);
  }, true);
  document.addEventListener("click", e => {
    const bouton = e.target.closest?.('button, input[type="submit"], [role="button"]');
    if (!bouton || (bouton.form && bouton.type === "button")) return;
    relever(bouton.form || document);
  }, true);

  document.addEventListener("DOMContentLoaded", () => {
    let attente;
    new MutationObserver(() => {
      clearTimeout(attente);
      attente = setTimeout(verifier, 300);
    }).observe(document.documentElement, { childList: true, subtree: true, attributes: true });
    verifier();
  });
})();
