# Ramassetout

Petit jeu 2D en Rust : une balle jaune ramasse des pièces vertes.

La fenêtre fait 800×600. Cinq pièces apparaissent au départ. Chaque pièce touchée disparaît, le score augmente de 10, et une nouvelle pièce prend sa place tant qu’il en reste à ramasser. Après 10 pièces (score 100), l’écran affiche **Victoire !**.

## Commandes

| Touche | Action |
| --- | --- |
| Flèches | Déplacer la balle |
| R | Recommencer |
| Échap | Quitter |

## Lancer

Rust doit être installé ([rustup](https://rustup.rs/)).

```bash
cargo run
```

Le jeu utilise [Macroquad](https://github.com/not-fl3/macroquad) 0.4. Sur Linux, la compilation a besoin des bibliothèques graphiques habituelles (X11, OpenGL, ALSA).
