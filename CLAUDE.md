# rosm

Éditeur OSM de bureau en Rust (egui/wgpu), inspiré de JOSM. Le plan et les choix de conception sont dans
`PLAN.md`. Messages de l'interface en français, commentaires de code en anglais.

## Trouver les fichiers à modifier : passer par graphify

Le dépôt a un graphe de code dans `graphify-out/` (symboles, appels, imports, communautés). **Avant de chercher
à la main (grep, lecture de fichiers au hasard), interroge le graphe** pour savoir quels fichiers et quelles
lignes toucher, puis ne lis que ceux-là.

- `graphify def NOM`: où `NOM` est défini (`fichier:ligne`).
- `graphify callers NOM` / `graphify callees NOM`: qui l'appelle, ce qu'il appelle. À utiliser avant de
  changer une signature ou un comportement partagé.
- `graphify outline crates/app/src/net.rs`: les symboles d'un fichier avec leurs lignes.
- `graphify chain A B`: le chemin d'appels de A vers B.
- `graphify tests NOM`: les tests qui l'exercent.
- `graphify query "question en mots du code"`: pour une fonctionnalité qui traverse plusieurs fichiers
  (ex. `graphify query "upload changeset conflict"`). Ajoute `--budget 1500` si la réponse est tronquée.
- `graphify-out/GRAPH_REPORT.md`: vue d'ensemble (communautés, nœuds centraux).

Le graphe peut être en retard sur le code : confirme toujours dans le fichier ce qu'il indique avant de
l'éditer. Après avoir modifié du code, mets-le à jour (extraction AST, sans LLM, quelques secondes) :

```
graphify update .
```

`crates/app/assets/` (icônes SVG) est exclu du graphe via `.graphifyignore`.
