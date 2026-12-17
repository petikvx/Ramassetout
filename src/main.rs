//! Ramassetout — ramasser des pièces avec une balle.
//!
//! Flèches : déplacer la balle
//! R       : recommencer
//! Échap   : quitter

use macroquad::prelude::*;

/// Taille demandée pour la fenêtre.
const LARGEUR_FENETRE: i32 = 800;
const HAUTEUR_FENETRE: i32 = 600;

const RAYON_BALLE: f32 = 22.0;
const RAYON_PIECE: f32 = 14.0;
const VITESSE_BALLE: f32 = 340.0;

const POINTS_PAR_PIECE: i32 = 10;
/// Cinq pièces visibles au départ ; de nouvelles apparaissent jusqu'à ce total.
const PIECES_POUR_GAGNER: i32 = 10;
const PIECES_VISIBLES: usize = 5;

const MARGE_BORD: f32 = 36.0;

struct Piece {
    position: Vec2,
}

struct Jeu {
    balle: Vec2,
    pieces: Vec<Piece>,
    score: i32,
    pieces_ramassees: i32,
    victoire: bool,
}

fn configuration() -> Conf {
    Conf {
        window_title: "Ramassetout".to_owned(),
        window_width: LARGEUR_FENETRE,
        window_height: HAUTEUR_FENETRE,
        window_resizable: false,
        high_dpi: false,
        ..Default::default()
    }
}

fn largeur() -> f32 {
    screen_width()
}

fn hauteur() -> f32 {
    screen_height()
}

/// Position aléatoire, en restant à l'intérieur de l'écran.
fn position_aleatoire() -> Vec2 {
    vec2(
        rand::gen_range(MARGE_BORD, largeur() - MARGE_BORD),
        rand::gen_range(MARGE_BORD, hauteur() - MARGE_BORD),
    )
}

/// Nouvelle pièce, assez loin de la balle pour ne pas être ramassée tout de suite.
fn nouvelle_piece(balle: Vec2) -> Piece {
    loop {
        let position = position_aleatoire();
        let distance_min = RAYON_BALLE + RAYON_PIECE + 48.0;
        if position.distance(balle) >= distance_min {
            return Piece { position };
        }
    }
}

impl Jeu {
    fn nouveau() -> Self {
        let mut jeu = Self {
            balle: vec2(largeur() / 2.0, hauteur() / 2.0),
            pieces: Vec::new(),
            score: 0,
            pieces_ramassees: 0,
            victoire: false,
        };
        jeu.completer_pieces();
        jeu
    }

    /// Garde jusqu'à 5 pièces à l'écran, sans dépasser les 10 à ramasser.
    fn completer_pieces(&mut self) {
        while self.pieces.len() < PIECES_VISIBLES
            && self.pieces_ramassees as usize + self.pieces.len() < PIECES_POUR_GAGNER as usize
        {
            self.pieces.push(nouvelle_piece(self.balle));
        }
    }

    fn mettre_a_jour(&mut self, dt: f32) {
        if self.victoire {
            return;
        }

        let mut direction = Vec2::ZERO;
        if is_key_down(KeyCode::Right) {
            direction.x += 1.0;
        }
        if is_key_down(KeyCode::Left) {
            direction.x -= 1.0;
        }
        if is_key_down(KeyCode::Up) {
            direction.y -= 1.0;
        }
        if is_key_down(KeyCode::Down) {
            direction.y += 1.0;
        }

        // En diagonale, la vitesse reste la même grâce à la normalisation.
        if direction.length_squared() > 0.0 {
            self.balle += direction.normalize() * VITESSE_BALLE * dt;
        }

        self.balle.x = self.balle.x.clamp(RAYON_BALLE, largeur() - RAYON_BALLE);
        self.balle.y = self.balle.y.clamp(RAYON_BALLE, hauteur() - RAYON_BALLE);

        let mut index = 0;
        while index < self.pieces.len() {
            let touche = self.balle.distance(self.pieces[index].position) < RAYON_BALLE + RAYON_PIECE;
            if touche {
                self.pieces.remove(index);
                self.score += POINTS_PAR_PIECE;
                self.pieces_ramassees += 1;
            } else {
                index += 1;
            }
        }

        if self.pieces_ramassees >= PIECES_POUR_GAGNER {
            self.victoire = true;
            self.pieces.clear();
        } else {
            self.completer_pieces();
        }
    }

    fn dessiner(&self) {
        clear_background(Color::from_rgba(24, 28, 46, 255));

        for piece in &self.pieces {
            draw_circle(
                piece.position.x,
                piece.position.y,
                RAYON_PIECE,
                Color::from_rgba(46, 184, 110, 255),
            );
            // Petit reflet pour que la pièce se lise mieux qu'un simple disque.
            draw_circle(
                piece.position.x - 3.0,
                piece.position.y - 3.0,
                RAYON_PIECE * 0.38,
                Color::from_rgba(186, 240, 170, 255),
            );
        }

        if !self.victoire {
            draw_circle(self.balle.x, self.balle.y, RAYON_BALLE, GOLD);
            draw_circle(
                self.balle.x - 6.0,
                self.balle.y - 7.0,
                RAYON_BALLE * 0.28,
                Color::new(1.0, 1.0, 0.82, 0.85),
            );
        }

        draw_text(
            &format!("Score : {}", self.score),
            18.0,
            36.0,
            32.0,
            WHITE,
        );

        let reste = PIECES_POUR_GAGNER - self.pieces_ramassees;
        let progression = if self.victoire {
            "Toutes les pièces sont ramassées".to_owned()
        } else {
            format!("Pièces restantes : {reste}")
        };
        draw_text(&progression, 18.0, 64.0, 22.0, Color::from_rgba(170, 186, 214, 255));

        let instructions = "Flèches : déplacer     R : recommencer     Échap : quitter";
        let taille_instructions = 22.0;
        let mesure = measure_text(instructions, None, taille_instructions as u16, 1.0);
        draw_text(
            instructions,
            (largeur() - mesure.width) / 2.0,
            hauteur() - 22.0,
            taille_instructions,
            Color::from_rgba(186, 196, 216, 255),
        );

        if self.victoire {
            let titre = "Victoire !";
            let taille = 72.0;
            let mesure_titre = measure_text(titre, None, taille as u16, 1.0);
            draw_text(
                titre,
                (largeur() - mesure_titre.width) / 2.0,
                hauteur() / 2.0,
                taille,
                GOLD,
            );

            let sous_titre = "Appuie sur R pour rejouer";
            let mesure_sous = measure_text(sous_titre, None, 28, 1.0);
            draw_text(
                sous_titre,
                (largeur() - mesure_sous.width) / 2.0,
                hauteur() / 2.0 + 42.0,
                28.0,
                WHITE,
            );
        }
    }
}

#[macroquad::main(configuration)]
async fn main() {
    let mut jeu = Jeu::nouveau();

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::R) {
            jeu = Jeu::nouveau();
        }

        jeu.mettre_a_jour(get_frame_time());
        jeu.dessiner();
        next_frame().await;
    }
}
