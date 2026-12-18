<p align="center">
  <img src="../assets/brand/vidpilot-mark.svg" alt="VidPilot" width="100" />
</p>

<h1 align="center">VidPilot</h1>

<h3 align="center">Le studio automatisé pour les Shorts et la vidéo longue.</h3>

<p align="center">VidPilot transforme seul vos rushes en vidéo finie, prête à publier : analyser, choisir les moments, couper, sous-titrer, habiller, exporter — avec le titre, la description et les mots-clés pour la publier. Un moteur Rust, deux apps : <b>Windows</b> et <b>Android</b>.</p>

<p align="center">
  <a href="https://github.com/saraturned-boop/Concat/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/saraturned-boop/Concat/ci.yml?style=flat&logo=githubactions&logoColor=F8F8F8&label=Compilation&labelColor=000000" alt="Statut de compilation" /></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/Licence-AGPL%20v3-0568FD?style=flat&logo=gnu&logoColor=F8F8F8&labelColor=212123" alt="Licence : AGPL-3.0-or-later" /></a>
  <img src="https://img.shields.io/badge/Plateformes-Windows%20%C2%B7%20Android-0568FD?style=flat&labelColor=212123" alt="Plateformes : Windows et Android" />
</p>

> **Autres langues :** la liste des 27 langues se trouve dans [la version anglaise](../README.md).

## Ce à quoi VidPilot sert

- **Shorts, Reels, TikTok — faits à partir de vos rushes longs.** Le moteur regarde lui-même le matériau : il transcrit ce qui a été dit, trouve les moments les plus forts, garde chaque visage dans le cadre grâce au recadrage automatique, coupe les pauses et les mots de remplissage, et peut caler le montage sur le rythme d'une chanson.
- **La vidéo longue, finie automatiquement.** Le même flux produit une vidéo complète : coupe, sous-titres, habillage, export — jusqu'à 4K 60.
- **Un paquet prêt à publier avec chaque vidéo.** Un titre, une description et des mots-clés générés, qui partent avec le fichier fini.

> [!NOTE]
> **Où en est le projet :** le moteur et la chaîne d'analyse sous tout cela sont en place (voir *État*) ; l'orchestration en un clic et les métadonnées de publication générées automatiquement sont en développement actif — c'est la feuille de route de ce projet, et la direction que sert chaque changement ici.

## Points forts

- 🚫 **Pas de filigrane. Pas de compte. Pas d'envoi.** Vos rushes ne quittent jamais votre disque : tout tourne sur votre machine, hors ligne, IA comprise.
- 🤖 **Un moteur qui monte tout seul.** Moments trouvés, personnes suivies et cadrées, pauses et mots de remplissage coupés, temps forts musicaux suivis — un clic enchaîne tout en vidéo finie (en développement sur les deux apps).
- 💬 **Sous-titres automatiques** dans la langue que vous parlez, stylés et sur la timeline, avec surlignage mot à mot.
- 🗣️ **Synthèse vocale et clonage de voix** en local, ou une voix sortie de son bruit par isolation et nettoyage vocal.
- 🧍 **Suppression d'arrière-plan, chroma key, masques** — personnes et objets détourés pour vous, sur l'appareil.
- ✨ **Plus de 100 effets, filtres et transitions, 25 effets sonores**, images clés avec éditeur de courbes, rampes et courbes de vitesse.
- ✂️ **Coupe à l'image près :** multipiste, timelines multiples, ripple, timeline magnétique, annulation à chaque modification.
- 📤 **Export :** H.264, HEVC, AV1 sur les encodeurs de votre propre machine, jusqu'à 4K 60 en 10 bits.
- 🤝 **Scriptable de bout en bout :** un serveur MCP intégré (`concat --mcp`, [docs/MCP.md](MCP.md)) permet à Claude et à d'autres agents IA de monter les projets directement, plus une API JSON-RPC et un CLI.

## État

| Fait | En cours |
| --- | --- |
| Un moteur Rust, deux apps publiées (Windows, Android) — éditeur complet + la chaîne d'analyse automatisée (transcription, moments, personnes/recadrage, temps forts musicaux, pauses, mots de remplissage) | Le flux de production en un clic sur les deux interfaces |
| Les surfaces d'automatisation : serveur MCP, API JSON-RPC, CLI, modèles de projet | Titre, description et mots-clés générés automatiquement |
| 27 langues, local d'abord, modèles IA hors ligne | Le paquet de publication / l'aide à la mise en ligne |

## Compiler depuis les sources

Il vous faut Rust 1.95 ou plus récent (voir `rust-version` dans `src/Cargo.toml`), les bibliothèques de développement FFmpeg 7+, cmake et un compilateur C++.

```sh
cd src
cargo run -p concat          # la fenêtre de l'app
cargo test                    # la suite de tests
```

Pour Android : le moteur est compilé en croix avec `scripts/ffmpeg-mobile.sh`, `scripts/sherpa-mobile.sh` et `scripts/android-libs.sh`, puis `android-native/build-rust.sh` et `./gradlew assembleRelease` — voir `android-native/README.md`.

Si vous modifiez du texte affiché par l'interface, lancez `python3 scripts/locales.py` depuis la racine du dépôt. Détails complets : [CONTRIBUTING.md](../CONTRIBUTING.md).

## Pour les agents IA et les scripts

VidPilot est conçu pour être piloté par des agents : un serveur MCP intégré (`concat --mcp` — une ligne pour l'installer, [docs/MCP.md](MCP.md)), la même API servie en JSON-RPC, et `concat-cli` pilote le moteur sans interface. `AGENTS.md` à la racine du dépôt est le contexte contraignant pour tout agent travaillant dans ce dépôt.

## Crédits et licence

- VidPilot est un logiciel libre sous **[AGPL-3.0-or-later](../LICENSE)**.
- Il est bâti sur **[Concat](https://github.com/jub0t/Concat)**, l'éditeur vidéo libre et open source de [jub0t](https://github.com/jub0t) — VidPilot en est un fork, distribué sous son propre nom et sa propre marque (voir [TRADEMARK.md](../TRADEMARK.md)). Le nom Concat et son logo appartiennent au projet Concat.
- Le nom et la marque VidPilot appartiennent à ce projet : un triangle de lecture survolant un chevron de pilote, dans `assets/brand/vidpilot-mark.svg`.
