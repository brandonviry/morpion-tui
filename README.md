# Morpion (Tic-Tac-Toe)

Jeu de Morpion classique jouable directement dans le terminal, développé en Rust.

## Caractéristiques

- Interface utilisateur colorée et interactive dans le terminal
- Navigation intuitive avec plusieurs schémas de contrôle (flèches, WASD, HJKL)
- Détection automatique des victoires et des matchs nuls
- Possibilité de recommencer une partie à tout moment
- Code entièrement commenté et structuré

## Prérequis

- [Rust](https://www.rust-lang.org/) (version 2024 edition)
- Un terminal compatible avec les séquences ANSI

## Installation

1. Clonez ce dépôt :
```bash
git clone https://github.com/brandonviry/morpion-tui.git
cd morpion-tui
```

2. Compilez le projet :
```bash
cargo build --release
```

## Utilisation

Lancez le jeu avec :
```bash
cargo run
```

Ou exécutez directement le binaire compilé :
```bash
./target/release/morpion
```

## Contrôles

### Déplacement du curseur
- **Flèches directionnelles** : Haut, Bas, Gauche, Droite
- **WASD** : W (haut), S (bas), A (gauche), D (droite)
- **HJKL** (Vim) : H (gauche), J (bas), K (haut), L (droite)

### Actions
- **Espace** ou **Entrée** : Placer votre symbole
- **R** : Recommencer une partie
- **Q** ou **Échap** : Quitter le jeu

## Règles du jeu

Le Morpion est un jeu à deux joueurs (X et O) qui se joue sur une grille de 3×3 :

1. Le joueur X commence toujours en premier
2. Les joueurs placent alternativement leur symbole dans une case vide
3. Le premier joueur qui aligne trois symboles identiques (horizontalement, verticalement ou diagonalement) gagne
4. Si toutes les cases sont remplies sans alignement, la partie est nulle

## Structure du code

- **Player** : Énumération représentant les deux joueurs avec leurs symboles et couleurs
- **Game** : Structure principale gérant l'état du jeu (grille, joueur actuel, curseur, etc.)
- **draw_board()** : Fonction de rendu de l'interface utilisateur
- **main()** : Boucle principale de gestion des événements

## Dépendances

- [crossterm](https://crates.io/crates/crossterm) (v0.28) : Bibliothèque multiplateforme pour la manipulation du terminal

## Auteur

VIRY Brandon

## Licence

Ce projet est développé à des fins de teste de ZED
