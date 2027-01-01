<!-- =============================================================================
EH3D-BUNGARD-GUI
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-BUNGARD-GUI banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-BUNGARD-GUI
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | 🇫🇷 <b>Français</b> | <a href="README_ita.md">🇮🇹 Italiano</a> | <a href="README_deu.md">🇩🇪 Deutsch</a> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### La fenêtre moderne pour les machines Bungard CCD : un lanceur, une vue 2D et une vue 3D du travail, perçage et fraisage ensemble, en huit langues

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Tests-851-0f6cbd.svg" alt="Tests">
  <img src="https://img.shields.io/badge/Version-0.5.0-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-scaffolding-FFB020.svg" alt="Maturity">
</p>

---

**Vérification d'honnêteté - ce qui tourne aujourd'hui :** un programme Rust avec une fenêtre et 851 tests qui s'exécutent sur un ordinateur. Le lanceur propose l'interface moderne ou les programmes classiques de perçage et de fraisage pour une machine avec changement d'outil manuel (MTC) ou automatique (ATC). Le visualiseur ouvre des fichiers de perçage, des fichiers de tracé HP-GL et des archives ZIP de travaux (depuis un navigateur de dossiers, par glisser-déposer ou depuis la ligne de commande), dessine la vue en plan avec chaque trou par diamètre de foret et les trajets de fraisage par-dessus, montre la machine en 3D avec la table de la taille choisie dans la configuration, panélise la carte et suit le travail pendant qu'il tourne. Le travail s'exécute dans le **simulateur** des moteurs de EH3D-DRILLPRO et EH3D-ROUTEPRO ; le même fichier de machine qu'ils lisent décide comment on atteint une vraie machine (le RS-232 de l'ordinateur, un adaptateur USB-RS232, ou le EH3D-NODE-BUNGARD directement ou via EH3D-SERVER), et **aucune de ces voies n'a été essayée depuis cette fenêtre**. Les fenêtres de connexion, de réglages et d'outils changent les valeurs qu'elles offrent, les fichiers entiers de machine et d'outils ne sont pas encore modifiables.

---

> **État de la sûreté et de la sécurité :** ce programme n'est pas un système de sécurité. Il ne gère pas les fins de course ; son bouton d'urgence est un arrêt par le programme et ne remplace pas l'arrêt d'urgence de la machine. Il n'a jamais piloté une vraie machine. Avec une connexion réelle dans le fichier de la machine, le travail déplacerait la machine via les moteurs de EH3D-DRILLPRO et EH3D-ROUTEPRO : lisez d'abord leurs notes, retirez l'outil, gardez une main sur l'interrupteur de la machine et soyez prêt à arrêter le travail. Ces moteurs arment leur barrière de sécurité dès qu'ils se connectent : la connexion réelle est la déclaration de l'opérateur que la machine est prête. Le projet est indépendant : il n'est ni fabriqué, ni approuvé, ni soutenu par Bungard Elektronik, et les noms de produits n'apparaissent que pour dire avec quels formats de fichiers et quelles machines il est prévu de fonctionner.

## 📋 En un coup d'œil

| | |
|---|---|
| Version | `0.5.0` |
| Maturité | Fonctionnel |
| Tests | 851 |
| Pile technique | Rust |
| Sur du matériel réel | Non. Il n'a tourné que sur le simulateur et sur un ordinateur ; aucune machine n'a été pilotée depuis cette fenêtre |

**Aller à :** [Présentation](#-présentation) · [Architecture](#-architecture) · [Démarrage rapide](#-démarrage-rapide) · [Tests](#-tests) · [Structure](#-structure-du-dépôt) · [Liés](#-projets-liés)

## 🚦 État du projet

Chaque ligne est une partie de ce dépôt et le feu dit où elle en est aujourd'hui. Elle est écrite d'après ce que le dépôt peut montrer (tests, compilations, exécutions), pas d'après ce qui est prévu.

🟢 Fait et vérifié · 🟡 Fonctionne, avec des limites connues · 🟠 À moitié fait ou pas encore vérifié · 🔴 Pas fait ou ne fonctionne pas

| Domaine | État | Ce que cela veut dire ici |
|---|---|---|
| Fenêtre et lanceur | 🟡 | Une fenêtre Rust avec un lanceur (l'interface moderne ou les programmes classiques), cinq thèmes et huit langues ; elle tourne sur un ordinateur et a été regardée avec des images du travail simulé. |
| Vues | 🟡 | La vue en plan (trous par diamètre, trajets de fraisage) et la vue 3D de la machine avec rails, table perforée, portique mobile et rack d'outils, ajustée à la taille de la table ; toutes deux se déplacent et se zooment. Un trajet de fraisage est dessiné à la profondeur où son outil coupe et suit la table mesurée ; chaque point du trajet a sa hauteur, calculée à partir de l'outil et de la table mesurée. |
| Fichiers et panélisation | 🟡 | Les fichiers de perçage, HP-GL et les archives ZIP s'ouvrent depuis un navigateur, par glisser-déposer ou depuis la ligne de commande ; la carte est répétée en trois modes. Essayé avec les petits fichiers d'exemple de ce dépôt. |
| Réglages | 🟠 | La largeur et la profondeur utiles de la table se changent et s'enregistrent dans les fichiers de la machine ; le reste des fichiers de machine et d'outils s'édite encore avec les programmes classiques. |
| Pilotage de la machine | 🔴 | Le travail passe par les moteurs de EH3D-DRILLPRO et EH3D-ROUTEPRO, donc en principe toutes leurs connexions sont là ; il n'a tourné que sur le simulateur. La fenêtre de Connexion choisit la liaison (le RS-232 de l'ordinateur, un adaptateur USB-RS232, le nœud EH3D ou le serveur EH3D), la teste et l'enregistre dans le fichier de la machine, et Pause retient la machine à la fin du trou ou du tracé en cours, tête dégagée de la carte (un travail du serveur ne se met pas en pause d'ici). |
| Tests | 🟡 | 851 tests passent sur un ordinateur (`cargo test --all-targets --features gui`) : le lanceur, les réglages, la lecture des fichiers vers la scène, les profils de machine, le panneau et la ligne de commande. Aucun ne touche une machine. Elles incluent une simulation à graine fixe de un travail coupé puis repris, avec pannes injectées et reprise. |
| Paquets prêts à l'emploi | 🟠 | Un workflow compile le programme pour Windows (64 et 32 bits), et Linux avec les fichiers d'exemple ; les versions publiées de ce dépôt les contiennent. |

## 🎯 Présentation

* Le **lanceur** : l'interface moderne, ou les programmes classiques de perçage et de fraisage pour une machine avec changement d'outil manuel ou automatique ; ils sont lancés comme les programmes qu'ils sont quand ils se trouvent à côté de celui-ci. Le choix peut être mémorisé.
* La **vue en plan** : la table avec chaque trou par diamètre de foret et les trajets de fraisage par-dessus, déplacée à la souris et zoomée à la molette ; un bouton (ou un double clic) remet la vue en place.
* La **vue 3D de la machine** : rails, table perforée, portique mobile et rack d'outils, avec la table de la taille réglée dans la configuration. On la fait tourner en glissant, on la zoome à la molette et on la déplace avec Maj ou le bouton droit. Les profils de machine (CCD/2, CCD, CCD Premium et CCD XL) viennent des dimensions publiées ; la machine est reconnue par la table de la configuration.
* **Ouvrir des fichiers** : un fichier de perçage, un fichier HP-GL ou une archive ZIP contenant un travail, depuis une fenêtre Ouvrir avec navigateur de dossiers et lecteurs, en déposant les fichiers sur la fenêtre, avec `Ctrl+O`, ou donnés en ligne de commande. Un nom dans une archive qui sortirait du dossier de travail n'est pas listé, et aucun fichier n'est lu au-delà d'une limite de taille.
* **Panélisation** : des copies de la carte en colonnes et en lignes, placées selon l'écart entre cartes, selon la distance de l'une à la suivante, ou autant qu'il en tient sur la table ; les copies sont dessinées et le travail les réalise.
* Le **travail** : il s'exécute avec les moteurs des programmes classiques et leur fichier de machine (`demo` simulateur, `rs232`, `usb`, `node` ou `server`), montre l'avancement et pose à l'opérateur les questions de la machine (la broche, le changement d'outil).
* La **carte et les outils** : une bibliothèque de matériaux de base de nombreux fabricants (Bungard, Fortex, CIF, FR-4 générique, CEM et FR-2, Isola, Panasonic, Shengyi, ITEQ, Ventec, Nelco, Arlon, Rogers, Taconic, Bergquist, DuPont, MG Chemicals, MSC, Yuxinda, ThinFlex), avec les valeurs de leurs fiches techniques quand les fabricants les publient (sinon le champ reste vide), choisie par matériau, épaisseur, cuivre, faces cuivrées et taille, et mémorisée ; les outils du travail sont listés en perçage ou fraisage avec leur avance et leur vitesse, celui qui travaille est éclairé, et chaque valeur a des valeurs par défaut (selon le diamètre du foret et le matériau de la carte) ou peut être cliquée et saisie. La liste réunit les matériaux écrits à la main et la base de matériaux de la suite (les stratifiés, les cartes PTFE et RF, à charge céramique et à âme métallique qu'une machine pour cartes peut percer et fraiser : plus de 650 au total), se restreint par fabricant, par type ou par les mots saisis dans une zone de recherche et suit l'ordre alphabétique ; un matériau dont le fabricant ne donne ni épaisseur ni cuivre figure aussi, marqué comme sans données du fabricant, et la fenêtre demande ces deux valeurs (une zone pour les saisir, avec des valeurs usuelles pour commencer qui ne sont jamais présentées comme des données du fabricant).
* **Plaques sans cuivre à fraiser et à percer :** en plus des cartes cuivrées, la bibliothèque contient des plaques nues dans leurs épaisseurs habituelles (alliage d'aluminium de 0,2 à 5 mm, cuivre de 0,1 à 5 mm, PTFE de 0,2 à 5 mm, contreplaqué de bouleau, MDF, balsa et tilleul de 0,5 à 5 mm, acrylique, polycarbonate, ABS, POM, nylon, PVC, HDPE, PETG, G10 et papier phénolique). Elles n'ont pas de cuivre (la fenêtre de la carte le dit et masque les faces cuivrées) ni de valeurs électriques que personne ne publie pour elles, et chaque type de matériau a ses propres valeurs de départ de vitesse, d'avance et de profondeur par passe pour le perçage et le fraisage, toujours dans les limites de la broche.
* Les **réglages** : le thème, la langue, la taille utile de la table, la vitesse de la simulation (un travail dure le temps de la machine, de x0,5 à x50), si le travail demande aux changements d'outil et au démarrage de la broche, et si cette fenêtre s'ouvre directement la prochaine fois. Les boutons s'éclairent sous le pointeur et s'enfoncent quand on les presse.
* **Ponts pour l'extérieur du panneau :** dans la fenêtre Panélisation l'extérieur peut être détouré avec des ponts qui retiennent les cartes jusqu'à leur séparation : combien par côté, quelle largeur et où (répartis, près des extrémités ou ensemble au milieu) ; la vue du plan montre les trajets coupés. Le fabricant, l'épaisseur et la taille de la carte se choisissent aussi dans des listes déroulantes.
* **Seconde face d'une carte (miroir) :** dans la fenêtre Panélisation le travail est retourné en miroir de gauche à droite ou de haut en bas autour des trous de fixation du travail, ou de son propre milieu s'il n'en a pas, perçage et fraisage ensemble ; cela s'annule et les fichiers d'origine ne sont pas touchés. Essayé seulement dans les tests, pas sur une machine.
* **Un trou, une ligne ou un texte à la main :** la fenêtre Ajouter les place d'après la position saisie, avec une police à traits propre pour le texte ; les fichiers du travail sont réécrits dans leur propre dossier, les originaux ne sont pas touchés et Annuler le retire. Essayé seulement dans les tests, pas sur une machine.
* **Broche et changeur d'outils à la main :** une fenêtre met la broche en marche et essaie le changeur ; chaque démarrage est d'abord demandé, Pause, Arrêt, Échap et le bouton d'urgence l'arrêtent, et elle est désactivée sans liaison réelle (et à travers le serveur). Essayé seulement avec le simulateur, jamais sur une machine.
* **Remplir les formes fermées (désactivé tant qu'on ne le demande pas) :** dans la fenêtre de panélisation, les formes fermées du fichier de fraisage peuvent être remplies par des coupes droites (et le remplissage retiré) ; la largeur de l'outil se règle à côté et deux lignes sont espacées de la moitié. Une forme située dans une autre reste debout et le centre de l'outil ne s'approche jamais d'un contour à moins de son rayon. Le fichier rempli est une copie ; l'original n'est pas touché. Un panneau est aussi réduit, avec un avis, à 10 000 copies et 1 000 000 de trous et de points. Essayé seulement dans les tests ; rien n'a été coupé sur une machine.
* **Étalonnage de la table :** un onglet de la fenêtre Réglages mesure la hauteur de la table sur une grille de points (7 par 5 par défaut), dessine la carte (bleu en bas, rouge en haut) avec l'écart et l'inclinaison en mm par mètre, et la garde avec la machine. Tant que le nœud palpeur n'est pas connecté, le palpeur est simulé et la correction des travaux n'est pas encore appliquée.
* **Le travail reprend après une panne :** pendant qu'un travail tourne, ce qu'il faut pour continuer (le fichier, le panneau, les trous percés) est enregistré en temps réel ; si la fenêtre, l'ordinateur ou la liaison tombe, le démarrage suivant demande s'il faut reprendre où il en était ou l'annuler. La fenêtre s'ouvre agrandie et les boutons du travail sont vifs (vert pour démarrer, bleu pour la pause, rouge pour arrêter).
* **Avis parlés :** en plus des tonalités, la fin du travail et la demande d'outil peuvent être dites par une voix, dans la langue et le genre choisis dans la même liste de sons (`sound_finish = voice:es:f`). Les voix du dossier `voices/` sont synthétiques (Piper) et libres de diffusion, avec une phrase lente et formelle ; il y a des voix pour l'anglais, l'espagnol, l'italien, l'allemand et le français (féminine et masculine) et pour le portugais et le chinois (masculine), le japonais n'en a aucune qui soit libre de diffusion et joue la tonalité, et il n'y a pas d'enregistrement réel d'une personne : mettez vos propres fichiers WAV dans les mêmes dossiers et ils les remplacent. Voir `voices/README.txt`.
* **Un catalogue d'outils :** une fenêtre (depuis celle des outils) liste plus de 450 outils à queue de 1/8 de pouce (3,175 mm) du mandrin d'une Bungard, en douze types : les forets de la série micro de 0,05 mm jusqu'à 7 mm (petits, de gamme moyenne et grands avec brise-copeaux), forets pour trous oblongs, fraises à denture diamant, à coupe descendante, montante, brise-copeaux et revêtues de diamant, fraises droites, fraises en V, à bout sphérique, forets à pointer et fraises à chanfreiner. Chacun a sa série, la longueur de son arête et les vitesses, les avances et la profondeur de passe du tableau du fabricant pour le FR-4 ; un clic dessine l'outil (avec ses cotes) et dit à quoi il sert, et une broche qui tourne moins que le tableau (24 000 tours par défaut, modifiable dans la fenêtre) reçoit le même outil avec des avances réduites en proportion. Une fraise en V indique la largeur de sa rainure à une profondeur. La carte d'exemple a l'isolation de quatre pistes, taillée avec une fraise en V (outil 3 de la table de fraisage).
* **Les travaux suivent la table, et le nœud de la tête de perçage :** une case de l'onglet d'étalonnage fait corriger leur Z au perçage et au fraisage avec la carte de la table (seulement une carte complète, seulement sur demande) ; une fenêtre (depuis celle de Connexion) règle comment on atteint EH3D-NODE-BUNGARD-AUX (non utilisé, direct ou par le serveur), son adresse, son jeton et si sa caméra est affichée, et montre l'image de la caméra, la vitesse et la température de la broche, la sortie de protection et une mesure de la table sous la tête. Par le serveur elle interroge le nœud par le serveur, avec l'adresse, le jeton et l'id de machine de la fenêtre de connexion (le serveur garde le jeton du nœud) ; le palpeur de l'étalonnage est encore simulé. Pour un nœud écrit `https://`, la fenêtre garde aussi l'empreinte de son certificat et signale si elle manque ou a changé (non essayé sur la carte).
* **Plus facile à lire et à déplacer :** la liste des outils de la carte du travail défile au lieu de pousser les couches hors de la fenêtre, chaque liste déroulante ouverte a une barre qui fonctionne (glisser, cliquer, molette), un bouton de la vue 2D déplace seulement le dessin sur la carte et la table, chaque outil de fraisage a sa propre couleur dans les vues 2D et 3D (un fichier avec trois fraises montre trois couleurs), et les ponts sont coupés dans le contour d'une carte même avec une seule copie, et seulement dans le contour, jamais dans les poches et pistes intérieures.
* **Animations discrètes :** les écrans et les fenêtres apparaissent en fondu et, pendant un travail, l'anneau de la tête respire et émet une onde, les tirets des trajets encore à couper avancent le long de ceux-ci, une lumière traverse la barre de progression et l'outil qui travaille respire dans la liste. Au repos, rien ne bouge.
* **Un résumé avant le départ :** sur la vue du travail, une fenêtre énumère ce qu'il fait, sa durée, jusqu'où va chaque axe (un essai à blanc du plan exact) et ce qui semble faux dans le fichier (un travail minuscule ou loin du coin, plus grand que la table ou étiré par une échelle différente de 1) ; OK lance le travail et Annuler le laisse. Un plan qui mènerait un axe au-delà de sa course est refusé (`dry_run = reject`, par défaut) ou seulement signalé (`warn`) ; `confirm_start` dans le fichier de la machine supprime la fenêtre. La mesure et le résumé viennent de `eh3d-summary` dans EH3D-COMMON, si bien que tous les programmes disent la même chose.

## 🧩 Rôle dans EH3D

EH3D-BUNGARD-GUI est l'interface moderne des machines Bungard dans la famille EH3D. Elle dépend par chemin des dossiers voisins EH3D-COMMON (la scène, les thèmes et les textes en huit langues de `eh3d-view`, et le lecteur ZIP de `eh3d-archive`), EH3D-DRILLPRO et EH3D-ROUTEPRO (leurs moteurs et leurs programmes classiques) : ils doivent se trouver à côté de celui-ci.

## 🏛️ Architecture

<p align="center">
  <img src="images/architecture.svg" alt="Architecture de EH3D-BUNGARD-GUI : qui l'utilise, ce qu'il contient et de quoi il dépend" width="100%">
</p>

Comment les parties de ce dépôt s'articulent : qui l'utilise, ce qu'il contient et de quoi il dépend. L'image est dessinée à partir de `docs/architecture.json` et vérifiée par rapport au code.

## 🖼️ Captures d'écran


<p align="center">
  <img src="images/screenshots/main.png" alt="écran principal" width="100%">
</p>

<p align="center"><em>L'écran principal : le travail avec ses outils à gauche, la vue en plan de la carte au centre et la machine en 3D à droite, avec la progression du travail dessous.</em></p>

<p align="center">
  <img src="images/screenshots/viewer-3d.png" alt="machine en 3D" width="100%">
</p>

<p align="center"><em>La machine en 3D, tournée de côté : le châssis, la table et la tête au-dessus de la carte, avec le bouton d'arrêt d'urgence et le bouton qui ouvre le panneau de déplacement de la machine.</em></p>

<p align="center">
  <img src="images/screenshots/atc-slots.png" alt="positions des outils dans la barre" width="100%">
</p>

<p align="center"><em>Les positions des outils dans la barre du changeur d'outils : chaque outil du travail a sa place, et le travail ne démarre pas tant qu'un outil n'en a pas.</em></p>

<p align="center">
  <img src="images/screenshots/settings.png" alt="réglages généraux" width="100%">
</p>

<p align="center"><em>La fenêtre des réglages, onglet Général : thème, langue, unités, vitesse de la simulation et plein écran.</em></p>

<p align="center">
  <img src="images/screenshots/board.png" alt="fenêtre de la carte" width="100%">
</p>

<p align="center"><em>La fenêtre de la carte : fabricant, matériau, épaisseur, cuivre et taille, avec une bibliothèque de plus de 650 matériaux de base.</em></p>

## ✨ Fonctionnalités

* Thèmes : Forge (par défaut), Neon Arcade, Glass Pro, le gris classique de Windows et un qui suit les couleurs de Windows.
* Huit langues dans toute la fenêtre : anglais, espagnol, français, italien, allemand, chinois, japonais et portugais européen.
* Les zones de texte ont le menu du bouton droit (Couper, Copier, Coller, Tout sélectionner, Annuler) et acceptent les raccourcis habituels ; la largeur de la liste du travail, de la vue en plan et de la vue de la machine se règle en faisant glisser les fines barres qui les séparent (un double clic rend la valeur par défaut) ; la fenêtre peut occuper tout l'écran (F11 ou Réglages) ; une carte qui ne tient pas sur la table de la machine active, même tournée de 90 degrés, est signalée ; et la liste des cartes est triée par ordre alphabétique et montre aussi d'un coup les cartes de tous les fabricants.
* Profils de machine avec les dimensions publiées et une table réglable : la machine en 3D grandit avec la zone utile de la configuration.
* Une fenêtre des machines et stations : avec la connexion au serveur elle montre toutes les machines du serveur groupées par station, ce que fait chacune, son travail avec l'avancement, les travaux prêts, et choisit la machine à laquelle vont les travaux de la fenêtre ; `--fleet FICHIER.json` montre une réponse enregistrée sans serveur.
* Choisir un modèle de machine dans les réglages ajuste les deux vues à sa table : le plan 2D, la machine 3D (châssis, rails, portique et magasin d'outils de ce modèle) et le zoom repartent avec les nouvelles mesures.
* Travaux dans des archives ZIP : le premier fichier de perçage et le premier de fraisage sont montrés, les autres sont listés pour être chargés d'un clic.
* Panélisation en trois modes (écart, pas, autant qu'il en tient) avec les copies dessinées sur la table.
* Avancement du travail en direct et questions de la machine à l'opérateur.
* Une ligne sous la barre de progression dit ce que fait le travail : l'outil en cours (numéro, diamètre, type, nom dans le catalogue et place dans le magasin), ses étapes faites sur le total, l'outil suivant, les outils terminés, le temps restant et l'état ; c'est pareil en simulation. La conception est verrouillée pendant que la machine travaille.
* Une fenêtre À propos avec la version, la licence et la connexion utilisée.
* Réglages en onglets avec tous les modèles Bungard MTC et ATC (table, changeur d'outils, limites) et les unités des pas et des coordonnées (mm ou mil), le tout avec un effet réel sur le travail.
* Un bouton d'arrêt d'urgence qui peut être affiché et masqué, et que l'on déplace, machine à l'arrêt, en faisant glisser la poignée à côté avec le doigt ou la souris (ou le bouton lui-même avec le bouton droit de la souris) ; toucher le bouton arrête toujours. Un arrêt activé ne se lève qu'en maintenant le bouton enfoncé une seconde (`estop_release_hold_s` dans le fichier des réglages). Lui et les boutons d'arrêt agissent dès que le bouton de la souris est enfoncé, il reste accessible par-dessus toute fenêtre ou liste ouverte, et Échap arrête un travail en cours avant de fermer quoi que ce soit (essayé seulement dans des tests, pas sur une machine) ; Start s'éteint pendant le travail et revient avec Pause ou Stop ; la simulation continue en arrière-plan.
* Un panneau pour déplacer la machine à la main (le bouton à quatre flèches de la barre de la vue de dessus) : une croix pour X et Y et une colonne pour Z, des pas de 0,01 à 50 mm ou une flèche maintenue, trois vitesses, la position de la machine et de la pièce, les zéros, l'origine machine et quatre positions enregistrées. La tête bouge dans la vue de dessus et dans la vue 3D et, avec une liaison, par le jog de la fenêtre Offset de DRILLPRO et ROUTEPRO ; elle ne bouge pas pendant un travail ni avec l'arrêt d'urgence. Les pas et les vitesses sont dans un fichier (`bungard-gui.jog.cfg`). Avec une liaison réelle, il demande d'abord, par oui ou non, avant que la machine aille à son origine (au premier mouvement et à la fermeture du panneau). Non essayé sur une machine réelle. Sur une liaison réelle, les trois vitesses ne sont pas proposées : la vitesse est celle de la machine.
* Ouvrir un autre fichier ou fermer la fenêtre avec des modifications non enregistrées demande d'abord confirmation ; fermer pendant un travail demande s'il faut l'arrêter et quitter ou continuer. Un travail coupé reprend avec sa rotation, sa carte et les outils des chargements précédents, et une carte déplacée dans la fenêtre n'est pas envoyée au serveur EH3D, qui n'accepte pas encore ce déplacement (essayé seulement dans les tests, pas sur une machine).
* Une vue 2D qui suit chaque outil, fait tourner ensemble les fichiers de perçage et de fraisage et déplace la carte ; une bibliothèque de plus de 650 matériaux de base ; des sons à la fin du travail et au changement d'outil.
* Fichiers d'autres programmes : le contour d'une carte Gerber (`.GKO`, `.GM1`, `.GML` ou un `.GBR` qui se déclare profil) et un dessin DXF s'ouvrent comme travaux de fraisage ; les cercles et arcs des fichiers de tracé (`CI`, `AA`, `AR`) sont découpés en cordes selon l'angle de corde de la configuration.
* Un travail qui ne tient pas sur la table est refusé avant de commencer ; la fenêtre Ouvrir liste les derniers fichiers ouverts ; la fenêtre des outils compte les trous de chaque foret sur la carte et dans tous les travaux, avec un bouton qui remet les compteurs à zéro.
* La largeur et la profondeur de la carte s'échangent d'un geste (un bouton dans la fenêtre des cartes et une icône dans la vue 2D qui tourne la carte seule, le dessin restant où il est), car une carte qui n'entre pas dans la machine entre souvent tournée ; les outils de la barre des modèles ATC sont dessinés ronds en 3D ; une défaillance dans un travail arrête la machine et s'affiche, et chaque plantage est aussi consigné dans `eh3d-crash.log` dans le dossier de configuration.
* La fenêtre des outils s'ouvre sur un fichier que vous ouvrez (depuis la fenêtre Ouvrir, les récents ou par glisser-déposer), comme les programmes classiques montrent les outils d'un fichier après l'avoir chargé ; une case des réglages la désactive.
* Listes déroulantes là où un choix a beaucoup de valeurs : le thème, la langue, le modèle de la machine et le son de chaque événement se choisissent dans une liste qui défile, au lieu de rangées de boutons. La fin du travail et la demande d'outil ont chacune leur liste de 60 sons, des aigus aux graves (carillons, notes montantes et descendantes, fanfares, bips, alarmes, coups, sirènes), la tonalité standard, aucun ou un fichier à soi ; le choix est joué.
* **Lumière et contrôle qualité avec la caméra de la tête :** la fenêtre du nœud allume et éteint l'anneau de LED, et la fenêtre Contrôle qualité regarde la carte après le travail : elle juge les trous du travail (présents, ronds, à la bonne taille, à leur place), les canaux fraisés (aussi larges que l'outil, réguliers, sans pincement) et la photo elle-même, marque chaque trou sur l'image, affiche un verdict grand comme un panneau (VALIDE, NON VALIDE ou non évaluable) et fait dire la même chose à l'anneau en couleur. Les profils (standard, pas fin, prototype), les tolérances, l'échelle et son étalonnage sur un trou connu sont gardés dans un fichier et donnés au serveur. Le résultat peut aussi être dit à voix haute : deux sons de plus dans les réglages, pour un contrôle correct et un qui ne l'est pas, chacun éteint, un bip, un son du catalogue, un fichier à vous ou une voix qui dit que le contrôle visuel de la carte est correct ou n'est pas correct, comme les autres sons.
* **Une machine en 3D qui se comporte comme la vraie :** au repos la tête attend en home, et déplacer la carte dans la vue en plan ne la déplace jamais. Au début d'un travail la machine démarre, fait son home, se rend au premier point du travail et ce n'est qu'alors que le travail commence, la tête le suivant, en perçage comme en fraisage ; à la fin elle retourne en home. Les barres des listes ont leurs flèches haut et bas.
* **Deux broches et un catalogue qui les connaît :** la machine porte la broche d'origine (63000 tr/min) ou celle avec variateur de fréquence (24000 tr/min), choisie dans les réglages, chacune avec ses limites (vitesse, avances XY et Z, outil le plus gros) gardées dans le fichier de réglages. Dans la fenêtre des outils chaque outil a un bouton Catalogue : on choisit un foret ou une fraise et ses vitesses, avances et passes vont à l'outil. Si la broche ne peut pas les donner, la fenêtre le dit : elle propose les valeurs utilisables (la même prise par tour, XY ou Z plus lents) ou marque l'outil comme incompatible et ne le laisse pas prendre. Les listes de cartes montrent 16 matériaux à la fois.
* **Perçage, fraisage ou les deux, outil par outil :** le perçage et le fraisage du travail s'activent ou se désactivent dans le panneau de gauche et dans la fenêtre des outils (les deux : d'abord le perçage puis le fraisage, l'un après l'autre, sans que la machine retourne en home entre les deux), et le point de chaque outil le désactive pour que le travail le laisse de côté.
* **Plusieurs fichiers à la fois et exemples professionnels :** la fenêtre Ouvrir choisit deux fichiers ou plus avec Ctrl+clic ou Maj+clic (perçage et fraisage ensemble ; plusieurs du même type forment un seul travail, avec les outils numérotés par leur diamètre). Le dossier `examples` du paquet contient quatre conceptions d'une vraie complexité, chacune avec son fichier de perçage et de fraisage : une carte à microcontrôleur 32 bits (barrettes, encoche USB, anneau de vias du LQFP), un étage d'entrée analogique à quatre voies (amplificateurs DIP, BNC et borniers, anneaux de garde, une fente d'isolement), un amplificateur et filtre 2,4 GHz (SMA de bord, clôtures de vias, couture du blindage, fraisage d'isolement le long de la ligne 50 ohms) et une alimentation 5 V 3 A (TO-220, électrolytiques, vias thermiques).
* **Huit langues :** toute la fenêtre parle anglais, espagnol, italien, allemand, français, portugais (du Portugal), chinois et japonais, les huit de la suite. Une langue que la fenêtre avait auparavant et n'a plus, demandée avec `--lang`, donne l'anglais et le signale.
* **Windows sans la fenêtre noire :** les programmes à fenêtre (celui-ci, DRILLPRO, ROUTEPRO et PHOENIX-CNC) n'ouvrent plus de console sous Windows ; lancés depuis un terminal, ils y écrivent toujours leur aide et leurs erreurs. **Des fenêtres qui se déplacent :** chaque fenêtre au-dessus de la principale se déplace par son haut et porte une X dans son coin supérieur droit.
* **Aperçu dans la fenêtre d'ouverture :** à droite de la liste, le plan du fichier de perçage ou de fraisage choisi est dessiné avant l'ouverture (trous avec leur diamètre, trajets, taille de la carte). Un interrupteur en dessous l'active ou le retire et la liste occupe la place que le plan laisse ; le choix est conservé. Un fichier qui n'est pas lu en entier (une rainure, un nombre illisible) n'a pas de plan.
* **Édition du travail dans la vue 2D :** un outil de la liste de gauche peut être retiré du travail (ses trous ou trajets disparaissent du fichier et de toutes les vues) ; dans la vue 2D l'outil de sélection prend trous et trajets d'un clic ou d'un cadre (de gauche à droite : ce qui est entièrement dedans ; de droite à gauche : ce que le cadre touche ; Ctrl ou Maj ajoute), et on peut les copier, les coller quelques millimètres plus loin, les couper et les supprimer, avec les boutons ou avec Ctrl+C, Ctrl+X, Ctrl+V, Ctrl+A et Suppr. Les fichiers écrits par une édition sont nouveaux ; l'original n'est jamais modifié.
* **Relief et icônes partout :** boutons, cases, zones de texte, barres des listes (avec leurs petits boutons à flèche) et boîtes des listes ont un dégradé, un liseré de lumière et une ombre, et répondent au pointeur par une lueur et en s'enfonçant quand on les presse, dans tous les thèmes ; le X du coin d'une fenêtre est rouge, tourne et brille sous le pointeur ; les petits boutons de la vue 2D et de la fenêtre d'ouverture sont des icônes avec une note qui en dit le nom.
* **Plus d'édition dans la vue 2D, démarrer à un outil et ports série :** ce qui est choisi peut être glissé (ou déplacé avec les flèches : 1 mm, 0,1 mm avec Maj, 10 mm avec Ctrl), coupé, et chaque édition peut être annulée et rétablie ; sur un panneau, un trou de n'importe quelle copie est le même trou de la carte. Chaque outil de la liste a un bouton pour commencer le travail par lui (les précédents sont laissés de côté) et montre combien de trous ou de trajets sont faits sur le total. Après la panelisation, les deux vues reviennent au milieu du travail. La fenêtre de connexion liste les ports série du système pour RS-232 et USB-RS232 et prend le premier d'elle-même.
* **Lanceur, panneaux et calques en relief :** les cartes du lanceur et les panneaux ont un dégradé, une ombre et une lueur sous le pointeur, la liste des outils du travail et les cases des calques répondent aussi au pointeur, et le "<" qui revient au lanceur est maintenant un bouton avec sa note.
* **Le changeur d'outils des modèles ATC :** avant de lancer un travail, une fenêtre montre les emplacements de la barre (l'emplacement 0 est l'outil de test, dans la broche, et reste libre) et ce qui va dans chacun, dans les emplacements choisis pour eux ; un travail avec plus d'outils que la barre n'en tient se fait par chargements : ceux qui tiennent, un arrêt pour recharger la barre et le reste. Les outils de perçage et de fraisage partagent un chargement tant qu'ils tiennent.
* **La barre d'outils des modèles ATC :** la barre située au bout de la machine, où les outils attendent, est dessinée dans la vue en plan et dans la vue 3D : ses places alignées avec leur numéro, les outils qu'elles portent (la couleur de leur taille et leur numéro), l'outil dans la tête, celui à prendre ensuite et la place libre où l'outil utilisé est déposé. Un bouton de la fenêtre des Réglages ouvre une fenêtre où l'on fixe la position exacte (X, Y, Z) du premier et du dernier outil et le nombre de places ; les places intermédiaires sont réparties à égale distance et enregistrées dans le fichier de la machine avec les autres places du changeur, à côté des longueurs des outils (38 mm, 21 mm de l'anneau à la pointe), de la hauteur à laquelle le mandrin circule au-dessus des outils et du côté par lequel il entre. **Rien de tout cela n'a été essayé sur une vraie machine.**
* **Où est chaque outil dans la barre (modèles ATC) :** les outils n'ont pas à être dans la barre dans l'ordre où le travail les utilise. La fenêtre « Positions dans la barre » (un bouton sous la liste des outils) liste chaque foret et chaque fraise du travail avec une liste déroulante d'emplacements pour chacun ; le travail ne démarre pas tant qu'un outil n'a pas d'emplacement, que deux en partagent un ou qu'un emplacement n'est pas défini dans le fichier de la machine, et l'avis dit lesquels. Les emplacements sont enregistrés pour chaque machine, par le type et le diamètre de l'outil et par son numéro, et « Attribuer dans l'ordre » et « Effacer l'attribution » les remplissent et les vident. Chaque changement d'outil, dans les moteurs de cet ordinateur et dans la requête au serveur, va à l'emplacement donné à l'outil.
* **Mises à jour depuis GitHub :** le bouton Mettre à jour de la fenêtre À propos cherche la dernière version de ce dépôt, montre la version installée et la nouvelle avec les notes de la version en texte simple, télécharge le paquet du système (Windows 64 ou 32 bits, ou Linux), vérifie son SHA-256 avec le fichier `.sha256` de la version et ne le met qu'ensuite à la place du programme en cours, en gardant l'ancien pour pouvoir annuler la mise à jour. Un paquet qui n'a pas le programme dans le dossier de la version annoncée par la publication n'est pas installé. Une version publiée après la 0.3.0 n'est installée qu'avec sa fiche signée avec la clé des publications, `eh3d-release.json`, qui doit nommer ce programme, cette version et le paquet téléchargé ; une publication qui donne une fiche ou une signature doit en outre s'y accorder. Il demande à chaque fois (il n'installe jamais seul), n'envoie rien sur la personne ni sur la machine et peut être coupé ; la recherche au démarrage, les heures entre deux recherches et l'adresse de l'API sont dans le fichier de réglages (`updates`, `updates_at_start`, `updates_interval_hours`, `updates_api_url`). Il est testé contre un serveur local qui joue GitHub, pas contre les vraies versions. Quand une recherche trouve une version plus récente, une ligne de la fenêtre principale le dit et nomme la fenêtre des mises à jour.
* **La broche dessinée :** la vue 3D dessine la broche d'origine aux dimensions de sa fiche technique ; les huit dimensions sont dans le fichier de réglages (`spindle_drawing`, en mm).
* **Les outils sont changés par la machine, et la simulation le montre :** sur les modèles ATC, l'opérateur n'a jamais à fournir un outil, ni en perçage ni en fraisage : la tête va à l'emplacement de l'outil dans la barre, le prend (en laissant celui qu'elle tenait à son propre emplacement), revient à la carte et travaille. La vue 3D suit les pas du plan : on voit donc les trajets vers la barre, les changements et les plongées, et sa broche est l'originale à sa taille réelle (174 mm de long, corps rond de 33 mm, nez de 20 mm avec un collier de 27 mm) avec l'outil du travail dans sa pince. En simulation, un fichier machine sans emplacements de la barre est planifié avec les emplacements avec lesquels la barre est dessinée ; avec une connexion réelle, les outils sont demandés tant que les emplacements ne sont pas réglés.
* **La barre supérieure** range ses boutons moyens en groupes, chacun avec une image et un mot : le fichier ; la carte, les outils et les copies ; les réglages, la connexion et les nœuds ; et le programme.
* **Catalogue Bungard dans la bibliothèque des cartes :** les quatre matériaux Bungard portent les données du catalogue 2024/25 (épaisseurs de 0,5 à 2,5 mm, cuivre de 18, 35 et 70 um et 105 um à 1,5 mm, les découpes standard et les panneaux de 510 x 570 et 510 x 1150 mm ; panneaux FR2, FR3 et CEM-1). Les flèches du catalogue de la broche, du contrôle de qualité et des matériaux, et les cases des nombres, ont aussi des icônes et du relief.
* **Le serveur depuis la ligne de commande :** `bungard-gui --server-status` demande au serveur EH3D comment il va et affiche les mesures de la liaison, et `bungard-gui --machines` liste les machines et les stations du serveur, tous deux sans fenêtre. Ils lisent `server_address`, `server_token`, `server_machine` et les limites de la liaison dans le fichier de machine (`server_timeout_s`, 1 à 120, 15 par défaut ; `server_retries`, 0 à 5, 2 par défaut ; `server_mdns`, `off` par défaut ; `server_max_answer_mib`, 1 à 256, 8 par défaut) et interrogent par le client de la suite (`eh3d-serverclient` d'EH3D-COMMON) : une limite de temps et des nouvelles tentatives à pauses croissantes pour chaque requête, et les refus du serveur sont expliqués par leur code dans la langue du système.

## 🔌 Interfaces

* **Fenêtre :** le lanceur et le visualiseur, à la souris et au clavier (`Entrée` valide le choix du lanceur, `Échap` revient en arrière, `Ctrl+O` ouvre des fichiers).
* **Ligne de commande :** `bungard-gui [FICHIER...] [--drill FICHIER.NCD] [--route FICHIER.PLT] [--zip TRAVAIL.ZIP] [--lang CODE] [--theme NOM] [--data DOSSIER] [--connection FICHIER] [--screen launcher|viewer] [--machine MODEL]` ; les fichiers sans option sont ouverts selon leur extension. `--modal`, `--panel`, `--yaw`, `--shot` et `--start` fixent une fenêtre, le panneau, la rotation de la vue 3D, une image de la fenêtre et le démarrage du travail, pour les images. `--help` (ou `-h`) et `--version` (ou `-V`) affichent les options et la version puis quittent ; une option mal écrite, donnée deux fois ou avec une valeur absurde (un panneau de zéro, un zoom de 0, un nom de fenêtre qui n'existe pas) est une erreur qui le dit, et une langue ou un thème inconnu nomme les choix possibles.
* **Un fichier qui n'est pas lu en entier n'est pas pris :** un tracé avec une coordonnée qui n'est pas un nombre est refusé, et un fichier de perçage avec des rainures ou un tel tracé n'est pas fusionné, tourné ni édité en une copie qui les perdrait sans rien dire.
* **Journal :** le programme écrit `bungard-gui.log` dans le dossier des réglages (`%APPDATA%\EH3D` sous Windows, `~/.config/eh3d` ailleurs ; les plus anciens sont `bungard-gui.log.1`, `.2`...). Chaque ligne porte l'heure locale, les secondes depuis 1970, la version, le processus, le niveau et la partie du programme. Il note le démarrage (version, système, options, dossiers, les réglages lus), les changements de la fenêtre (focus gagné ou perdu, réduite, agrandie, plein écran, taille, écran), l'écran et la fenêtre du dessus, chaque action des boutons, les fichiers ouverts ou déposés et ce que leur lecture a trouvé, la connexion (testée, enregistrée, en échec), le travail (démarrage, pause, arrêt, fin de chaque partie, questions de la machine, arrêt d'urgence), les avis en rouge, la mise à jour, le fichier de reprise, les fils d'arrière-plan, un battement avec la mémoire du processus et du système et les temps des images, une panique avec sa trace et, sous Windows, une exception non gérée du système. Une ligne est sur le disque dès qu'elle est écrite ; la même ligne répétée est seulement comptée et un déluge de lignes est coupé. Les mots de passe, les clés et les jetons ne sont jamais écrits. Une exécution qui se termine d'elle-même écrit `=== clean exit` ; au démarrage suivant, s'il ne la trouve pas, le programme dit `previous run ended without a clean exit` et copie les dernières lignes du journal précédent. Le fichier de réglages accepte `log = yes|no` (yes), `log_level = error|warn|info|debug` (info), `log_max_kb` (1024 : taille à laquelle un nouveau fichier commence, de 64 à 65536), `log_files` (3 : combien de fichiers sont gardés, de 1 à 20) et `log_heartbeat_s` (30 : secondes entre deux battements, de 5 à 3600). La fenêtre Réglages a, dans l'onglet Général, une section Journal avec l'interrupteur, le niveau de détail (error, warn, info, debug), la taille maximale d'un fichier (256 KB, 1, 4 ou 16 MB) et deux boutons, l'un pour ouvrir le dossier du journal, l'autre pour copier le chemin de son fichier ; les changements s'appliquent au prochain démarrage du programme. Une exécution de capture (`--shot`) n'écrit pas de journal.
* **Rapport :** le bouton Rapport de la fenêtre des outils ouvre une fenêtre avec les pièces (les copies du panneau), les trous et les parcours par outil, la durée attendue du travail (une estimation) et ce qui semble anormal (un travail vide, un travail hors de la table, une carte qui ne rentre pas, un travail plus long que la limite), et un bouton copie le tout en texte. `bungard-gui --report --drill FICHIER.NCD --route FICHIER.PLT [--panel COLONNES,LIGNES] [--lang CODE]` écrit le même rapport dans le terminal, sans fenêtre. Les chiffres de l'estimation (secondes d'un trou, vitesse de la tête et de la coupe, secondes d'un changement d'outil, la limite d'un long travail) sont dans `bungard-gui.report.cfg`, à côté du fichier des réglages, par-dessus ceux de `src/report_defaults.cfg`. Les mots sont dans `locales/report/`, un fichier pour chacune des huit langues.
* **Machine :** via les moteurs de EH3D-DRILLPRO et EH3D-ROUTEPRO et le fichier de machine qu'ils partagent : le RS-232 de l'ordinateur, un adaptateur USB-RS232, le EH3D-NODE-BUNGARD ou EH3D-SERVER. Sans fichier de machine, le travail s'exécute sur le simulateur.

## ⚙️ Configuration

La connexion est le **fichier de machine** de EH3D-DRILLPRO et EH3D-ROUTEPRO (`machine.cfg`, avec `connection = demo|rs232|usb|node|server` et chaque valeur réglée sur une vraie machine) : `--connection FICHIER` y pointe, et sans lui le travail s'exécute sur le simulateur. `--data DOSSIER` est le dossier des fichiers de machine et d'outils des programmes classiques (`DRILLPRO.DCF`, `DRILLPRO.DTD`, `ROUTEPRO.RCF`, `ROUTEPRO.RTD` ; le dossier `testdata/` contient des exemples). La fenêtre des réglages change la largeur et la profondeur utiles de la table et les enregistre dans ces fichiers. Ce que la fenêtre mémorise (le choix du lanceur, la langue et le thème) est gardé dans un petit fichier du dossier de réglages de l'utilisateur, avec les autres programmes EH3D. `--theme forge|neon|glass|windows-classic|system` et `--lang en|es|it|de|fr|pt|zh|ja` choisissent l'aspect et la langue. Un fichier de perçage qui ne déclare pas le format de ses nombres est refusé tant qu'il n'est pas choisi avec `--drill-format NOM` (`mils`, `inch-2.4-tz`, `inch-2.4-lz`, `metric-3.3-tz`, `metric-3.3-lz` ; conservé dans `DRILLPRO.FMT` du dossier de données). Dans la fenêtre, un fichier de perçage refusé ouvre une question avec les formats et leur explication : seul un clic choisit, un format qui ne lit pas le fichier n'est pas gardé, et l'onglet du travail des réglages le change ensuite.

**Tous les réglages dans un seul fichier.** La fenêtre de connexion enregistre le fichier de machine, les fichiers de machine et d'outils des deux programmes et les fichiers de réglages de ce programme dans un seul fichier (« Enregistrer tous les réglages ») et les restaure (« Restaurer tous les réglages ») : la copie entière est d'abord lue et vérifiée, chaque fichier remplacé est conservé en `.bak`, et rien n'est enregistré ni démarré tant que le programme n'est pas redémarré. Le travail à reprendre, la carte de la table et les journaux n'en font pas partie.

**Les profondeurs sont écrites par l'opérateur.** La table d'outils d'exemple de `testdata/`, les valeurs par défaut de la fenêtre des outils et un outil pris dans le catalogue ne donnent jamais d'eux-mêmes plus de 0,1 mm à une fraise : écrivez la profondeur de chaque outil (par exemple 1,9 pour détourer une carte de 1,6 mm). Les tables que vous avez déjà ne sont pas modifiées.

**Changeur d'outils (modèles ATC).** Le changeur lit cinq lignes de plus du fichier de la machine, après les positions du support, chacune avec une clé et une valeur en mm : `RACK_TOOL_LENGTH` (38), `RACK_RING_TO_TIP` (21), `RACK_CLEARANCE` (8 : à quelle hauteur au-dessus des pointes des outils le mandrin se déplace d'une position à l'autre), `RACK_APPROACH` (-8 : le côté de la barre par lequel le mandrin entre en X, négatif depuis le côté de la table, 0 droit vers le bas sur la position) et `RACK_REACH_X` (150 : jusqu'où au-delà du bord de la table la barre peut se trouver). Un fichier sans ces lignes donne ces valeurs. La hauteur à laquelle un outil est saisi est le Z de sa position (réglé dans la fenêtre de la barre d'outils). **Rien de cela n'a été vérifié sur une vraie machine ATC et quatre points restent ouverts :** le côté par lequel le mandrin doit entrer, le Z auquel un outil est saisi, combien de positions a la barre de chaque modèle (15 ici : l'outil d'essai, 14 outils et le détecteur de casse) et si le lecteur DOS d'origine du fichier de la machine accepte les lignes `RACK_`. Tant qu'une machine ne répond pas, on les règle dans le fichier.

## 🚀 Démarrage rapide

```bash
cargo build --release --features gui
cargo test --all-targets --features gui
cargo clippy --all-targets --features gui -- -D warnings
cargo fmt --all --check
python -I tools/ci_validate.py
```

Lancez-le avec `run.bat` (Windows) ou `./run.sh` (Linux et macOS) ; les deux compilent d'abord la fenêtre si besoin et, sans argument, ouvrent le lanceur avec la carte de test de `testdata/` sur le simulateur. Ils demandent Rust et les dossiers voisins `EH3D-COMMON`, `EH3D-DRILLPRO` et `EH3D-ROUTEPRO`. `cargo run --release --features gui -- --zip TRAVAIL.ZIP` ouvre un travail empaqueté dans une archive ZIP. Sous Linux, la fenêtre demande X11 ou Wayland.

## 🧪 Tests

La suite compte 851 tests (`cargo test --all-targets --features gui`). Ils vérifient le lanceur et ce qu'il mémorise, les réglages, comment un fichier de perçage ou HP-GL devient la scène, les profils de machine, le panneau et la ligne de commande. Les moteurs qu'il utilise (protocole, mouvement, porte de sécurité) sont testés dans EH3D-DRILLPRO et EH3D-ROUTEPRO. La CI exécute aussi `cargo fmt --check` et `cargo clippy` avec les avertissements en erreurs, et `python -I tools/ci_validate.py` vérifie le manifeste, les versions, le journal des modifications et les huit README.

## 🏗️ Compilation et publication

La version se trouve dans `Cargo.toml` et dans `eh3d.project.json`, et chaque version a son entrée dans [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` compilent la fenêtre (`cargo build --release --features gui`) et `test.bat` / `test.sh` lancent les tests ; aucun ne change la version.

**Paquets prêts à l'emploi :** le workflow `Release binaries` de ce dépôt compile le programme pour Windows (64 et 32 bits), et Linux, chaque paquet avec la licence, ce README et les fichiers de test comme exemples, et son SHA-256. Les versions publiées de ce dépôt les contiennent.

## 📂 Structure du dépôt

<p align="center">
  <img src="images/repository-structure.svg" alt="Structure du dépôt EH3D-BUNGARD-GUI" width="100%">
</p>

<details>
<summary>Version texte de l'arborescence</summary>

```text
EH3D-BUNGARD-GUI/
├── src/
│   ├── gui.rs                                   la fenêtre : lanceur, vue en plan, vue 3D, avancement du travail
│   ├── gui/extra.rs                             ouvrir des fichiers, panélisation, réglages de la table, À propos, déplacer les vues
│   ├── gui/fleet.rs                             fenêtre des machines et stations du serveur
│   ├── inspection.rs gui/inspect.rs             le contrôle qualité du travail avec la caméra
│   ├── gui/machine3d.rs                         la machine de la vue 3D : démarrage, home, premier point, travail
│   ├── gui/opener.rs  gui/board.rs              fenêtres Ouvrir, carte, outils et réglages
│   ├── jobs.rs                                  un fichier de perçage ou HP-GL transformé en scène dessinée par les vues
│   ├── boards.rs                                la bibliothèque des matériaux de base, jointe à la base de la suite
│   ├── machines.rs                              les profils des machines Bungard et la zone de travail selon la table
│   ├── launcher.rs                              les choix du lanceur, les programmes classiques et ce qui est mémorisé
│   ├── link.rs                                  la liaison du fichier de la machine : les clés écrites
│   ├── configbundle.rs                          tous les réglages et tables dans un fichier, et leur retour
│   ├── machinefile.rs                           le fichier de la machine entier : vérifier, enregistrer une copie, rapporter une copie
│   ├── machinefile_text.rs                      les mots des boutons du fichier de la machine entier
│   ├── applog.rs gui/diag.rs                    le fichier journal du programme et ce que la fenêtre lui dit
│   ├── report.rs  gui/reportpane.rs             le rapport d'un travail à copier (fenêtre et --report)
│   ├── cli.rs                                   la ligne de commande
│   ├── lib.rs bin/                              la racine de la bibliothèque et l'exécutable bungard-gui
│   ├── spindle.rs                               les deux broches, leurs limites et si un outil convient
│   ├── updates.rs gui/update.rs                 la mise à jour depuis GitHub : version, paquet, somme de contrôle, installation et annulation
│   ├── jog.rs jog_text.rs                       le panneau manuel : logique et textes
│   ├── jog_defaults.cfg                         les valeurs de départ du panneau manuel
│   ├── catalogue.rs defaults.rs                 le catalogue de forets et les valeurs d'outil
│   ├── profile.rs                               le profilé aluminium des axes
│   ├── jobflow.rs jobinfo.rs                    l'ordre d'un travail et la barre d'état
│   ├── slots.rs panes.rs                        les places d'outils et les trois vues
│   ├── recovery.rs                              la sauvegarde pour reprendre après une panne
│   ├── report_defaults.cfg                      les chiffres du rapport d'un travail
│   ├── reportcmd.rs                             la commande --report, sans fenêtre
│   ├── server_wire.rs servercmd.rs              les requêtes au serveur et --server-status
│   ├── sshsig.rs updates_text.rs                la signature d'un paquet et ses textes
│   ├── gui/care.rs care_text.rs                 les questions avant de perdre des modifications
│   ├── gui/addobject.rs strokefont.rs           trou, ligne ou texte ajouté à la main
│   ├── gui/handpanel.rs handtool.rs             broche et changeur à la main
│   └── fixing.rs tool_text.rs                   trous de fixation et les textes
├── tests/                                       les tests qui regardent les fichiers du dépôt
├── testdata/                                    une petite carte : fichiers de perçage et de contour, et fichiers d'exemple de machine et d'outils
├── docs/                                        les sources des deux images
├── tools/                                       contrôle CI, contrôle du README et outils des images
├── images/                                      bannière, les deux images et les captures d'écran
├── locales/                                     les mots du rapport, huit langues
├── voices/                                      avis parlés
├── .github/                                     workflows de CI et de publication, modèles d'issues et de pull requests
├── build.sh build.bat                           compilent la fenêtre
├── run.sh run.bat                               démarrent la fenêtre, avec les fichiers de test sans argument
├── eh3d.project.json bump_manifest_version.py   manifeste et utilitaire de version
├── Cargo.toml Cargo.lock                        le paquet Rust et ses dépendances verrouillées
├── rust-toolchain.toml                          la toolchain Rust épinglée
├── CHANGELOG.md                                 ce qui a changé dans chaque version
├── AGENTS.md                                    les règles pour qui modifie le dépôt
├── SECURITY.md SUPPORT.md                       comment signaler une vulnérabilité et où poser des questions
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   comment contribuer, le code de conduite et la licence
```

</details>

## 🗺️ Feuille de route et limites connues

**Limites connues aujourd'hui**

* Aucun travail n'a été piloté depuis cette fenêtre sur une vraie machine : il n'a tourné que sur le simulateur des moteurs de EH3D-DRILLPRO et EH3D-ROUTEPRO.
* La fenêtre de Connexion n'écrit dans le fichier de la machine que les clés de la liaison ; celle des réglages écrit les clés qu'elle offre (la table, le modèle, les unités, les sons et la vitesse de la simulation) et celle des outils les avances, les vitesses et les profondeurs ; le reste des fichiers de machine et d'outils n'est pas modifié ici.
* La pause retient à la fin d'un trou ou d'un tracé, pas au milieu.
* Seules les machines CCD et CCD/2 sont pilotées ; les profils de la CCD Premium et de la CCD XL sont dessinés, mais leur propre unité de commande n'est pas prise en charge.
* La fenêtre demande les dossiers voisins EH3D-COMMON, EH3D-DRILLPRO et EH3D-ROUTEPRO à côté d'elle, car elle en dépend par chemin.

**Ensuite**

* Une pause au milieu d'un trou ou d'un tracé, pas seulement à sa fin.
* Un paquet avec les programmes classiques, pour qu'un seul téléchargement contienne tout.
* Un essai sur une vraie machine.

## 🌍 Langues

Le README et les textes existent en anglais, espagnol, français, italien, allemand, chinois, japonais et portugais européen.

## 🔗 Projets liés

* [EH3D-DRILLPRO](https://github.com/JuanenRac/EH3D-DRILLPRO) : le programme de perçage ; cette fenêtre utilise son moteur et son programme classique
* [EH3D-ROUTEPRO](https://github.com/JuanenRac/EH3D-ROUTEPRO) : le programme de fraisage ; cette fenêtre utilise son moteur et son programme classique
* [EH3D-COMMON](https://github.com/JuanenRac/EH3D-COMMON) : la vue (scène, thèmes, textes en huit langues) et le lecteur ZIP qu'utilise cette fenêtre
* [EH3D-NODE-BUNGARD](https://github.com/JuanenRac/EH3D-NODE-BUNGARD) : un nœud ESP32-S3 placé dans le boîtier de la machine, qui envoie les pas par son propre port série
* [EH3D-SERVER](https://github.com/JuanenRac/EH3D-SERVER) : le centre de la famille EH3D : il peut exécuter le travail sur la machine via son nœud

## 📚 Documentation

* [Connexion et réglage](https://github.com/JuanenRac/EH3D-DRILLPRO/blob/main/docs/CONNECTION.md) : le fichier de la machine, les connexions et chaque valeur (EH3D-DRILLPRO)
* [Notes du protocole](https://github.com/JuanenRac/EH3D-DRILLPRO/blob/main/docs/PROTOCOL.md) : ce que l'on sait de la façon dont l'unité de commande est pilotée (EH3D-DRILLPRO)
* [Journal des modifications](CHANGELOG.md)
* [Périmètre](docs/SCOPE.md): à quoi sert le programme, ce qu'il ne fera pas et ce qu'il ne décide jamais.
* [Exigences](docs/REQUIREMENTS.md): le registre des capacités, l'état de chacune et le test qui la montre.
* [État](docs/STATUS.md): ce qui existe, ce qui manque et ce qui reste ouvert.
* [Pas encore](docs/NOT_YET.md): de bonnes idées laissées de côté dans cette version.
* [Mentions des tiers](docs/THIRD_PARTY_NOTICES): les crates avec lesquelles le programme est construit, leurs licences et leurs mentions de droit d'auteur.
* [Ce dont la fenêtre a besoin du serveur EH3D](docs/SERVER_CONTRACT_NEEDS.md): les changements de l'interface des travaux que les programmes envoient déjà et que le serveur doit prendre en charge.
* [Règles pour modifier le dépôt](AGENTS.md): les règles pour qui modifie le dépôt.

## 🤝 Contribuer et communauté

* Avant une pull request, lancez `cargo fmt --all --check`, `cargo clippy --all-targets --features gui -- -D warnings`, `cargo test --all-targets --features gui` et `python -I tools/ci_validate.py` : tout doit passer. Voir [CONTRIBUTING.md](CONTRIBUTING.md) et le [code de conduite](CODE_OF_CONDUCT.md).
* Le README existe en huit langues : un changement de texte se fait dans les huit fichiers, et les deux images sont dessinées à partir de `docs/architecture.json` et `docs/structure.json` par `tools/make_architecture.py` et `tools/make_structure.py`.
* Ne décrivez pas comme fonctionnant sur une machine ce qui n'a été essayé que sur le simulateur.
* Signalez une vulnérabilité en privé : [SECURITY.md](SECURITY.md). Questions, idées et rapports : electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTEUR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LICENCE

Logiciel : GPL-3.0-or-later. Voir [LICENSE](LICENSE). Les conceptions matérielles de la suite utilisent la CERN OHL-S.
