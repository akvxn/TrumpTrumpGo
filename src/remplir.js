// Appelé par Rust, uniquement après un clic sur « Remplir » dans la barre du navigateur.
(function (origine, utilisateur, motDePasse) {
  if (location.origin !== origine) return;  // la page a changé entre-temps
  const visible = champ => !champ.disabled && champ.getClientRects().length > 0;
  const cible = [...document.querySelectorAll('input[type="password"]')].find(visible);
  if (!cible) return;
  const ecrire = (champ, valeur) => {
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(champ, valeur);
    champ.dispatchEvent(new Event("input", { bubbles: true }));
    champ.dispatchEvent(new Event("change", { bubbles: true }));
  };
  const avant = [...(cible.form || document).querySelectorAll("input")].filter(c =>
    ["text", "email", "tel"].includes(c.type) && visible(c) &&
    c.compareDocumentPosition(cible) & Node.DOCUMENT_POSITION_FOLLOWING);
  const nom = avant.find(c => c.autocomplete === "username") || avant.pop();
  if (nom && utilisateur) ecrire(nom, utilisateur);
  ecrire(cible, motDePasse);
})
