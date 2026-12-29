# Game ni Natta yo! Dokuro-chan: Kenkou Shindan Daisakusen — portage PC

<p align="center">
  <img src="dokuro-chan.webp" alt="ぴぴるぴるぴるぴぴるぴ〜♪" width="200">
</p>

[English](README.md) · Français · [日本語](README.jp.md) · [简体中文](README.zh-CN.md)

Portage Windows et Linux non officiel de *Game ni Natta yo! Dokuro-chan \~Kenkou Shindan Daisakusen\~* (ゲームになったよ！ドクロちゃん ～健康診断大作戦～, PS2, 2005). Il est réécrit en Rust à partir du code décompilé : le même jeu, avec les bugs de l'original corrigés.

Tout le jeu y est : l'histoire et ses fins, les cinq mini-jeux, le mode challenge, le scénario bonus, l'album, les options, les sauvegardes et les vidéos. Le jeu reste en japonais.

> [!IMPORTANT]
> **Aucun fichier du jeu n'est fourni.** Il vous faut votre propre copie de l'original.

## Démarrer

1. Posez l'image disque de votre jeu (version japonaise, SLPM-66186 ; le fichier `.iso`, quel que soit son nom) à côté de `dokuro_chan_ps2.exe` (`dokuro_chan_ps2` sous Linux).
2. Lancez le programme. Il n'y a rien à extraire ni à installer.

Le premier lancement vérifie l'image, ce qui prend quelques secondes. Si elle est refusée, `python Tools/crc32.py <fichier>` doit afficher `B9F5F0C5`.

## Commandes

| | Clavier | Souris | Manette (Xbox) |
|---|---|---|---|
| ○ Valider, page suivante | Entrée ou Z | Clic gauche, molette vers le bas | A |
| × Revenir, cacher le texte | Retour arrière ou X | Clic droit | B |
| □ Menu de l'histoire | Échap ou C | | X |
| △ Avance rapide | V, ou Ctrl tenu | | Y |
| Se déplacer | Flèches | Survol | Croix ou stick gauche |
| L1 Historique | Q | Molette vers le haut | LB |
| R1 Avancer les pages lues, ou tout | W | | RB |
| Start Lecture automatique, arrêter une vidéo | Espace, ou A dans l'histoire | | Start |

L2 et R2 sont sur A et S, ou les gâchettes. Alt+Entrée ou F11 : plein écran. Start + Select : quitter.

## Comment jouer

Lisez l'histoire, choisissez vos réponses, et gagnez les mini-jeux qui se présentent en chemin. Chacun, une fois joué, se rejoue depuis la chambre de Sakura.

| Mini-jeu | But | Commandes |
|---|---|---|
| **ドクロちゃん捕縛アミ** (le filet) | Vider la jauge de Dokuro en 40 secondes ; un coup raté la remplit | Direction pour viser un buisson (L1, R1, L2, R2 pour les coins), ○ pour frapper |
| **アドバンスド徒競走** (la course) | Arriver avant Dokuro | ○ en rafale pour courir, ↑ pour sauter, ↓ pour glisser |
| **水着で神経衰弱** (le memory) | Atteindre 8 points le premier : 2 par paire, 1 pour le joker | Directions et ○ |
| **桜くん私物キャッチ** (les affaires) | Tenir 50 secondes : attraper les objets, éviter les bombes | ← → |
| **バッティングエスカリボルグ** (la batte) | Dépasser 600 m en un des trois essais | ○ pour arrêter chaque jauge : la puissance en haut, le timing au milieu, l'angle à 45° |

Voir une fin ouvre le mode challenge : les cinq mini-jeux à la suite, plus durs. Y gagner 100 points ouvre le scénario bonus.

## Bugs corrigés

Le portage corrige 8 erreurs de l'original, dont :

- des messages d'information qui disparaissaient d'un coup au lieu de rétrécir ;
- un challenge raté qui n'assombrissait pas l'écran ;
- un bruitage qui revenait de la partie précédente sans jamais s'arrêter ;
- un curseur qui sautait sur la mauvaise option ;
- le signe de la lecture automatique, coupé en bas.

La difficulté n'a pas changé : les mini-jeux sont vérifiés image par image contre le code d'origine. La liste complète est dans [docs/moteur.md](docs/moteur.md).

## Sauvegarde

La sauvegarde est `Documents\My Games\Game ni Natta yo! Dokuro-chan Kenkou Shindan Daisakusen\save.json` sous Windows, et dans `~/.local/share` sous Linux. Avec un fichier `portable.txt` à côté du programme, elle va dans un dossier `saves` à côté de lui.

Pour garder l'image disque ailleurs, choisissez-la avec le bouton Browse, proposé quand elle est introuvable (sous Linux, écrivez son chemin dans `"assets"` → `"path"`).

## Compiler

Avec [Rust](https://rustup.rs) (stable), lancez `build.bat` sous Windows, ou `./build.sh` sous Linux (il faut aussi `pkg-config` et `libasound2-dev`). `build_linux.bat` fait la version Linux depuis Windows, avec WSL. L'archive est écrite dans `target/`.

[docs/](docs/) contient l'étude du jeu original, et [Tools/](Tools/README.md) les outils qui ont servi à la faire.

## Crédits et licence

Le jeu (2005) est tiré des romans de Masaki Okayu, édité par Idea Factory et développé par Design Factory. Tous les droits appartiennent à leurs propriétaires respectifs ; ce portage n'a aucun lien avec eux.

Portage : Copyright (C) 2026 Nyaldee, [GNU GPL v3.0](LICENSE). [Claude](https://claude.com), l'IA d'Anthropic, a contribué au code.
