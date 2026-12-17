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
const LONGUEUR_TRAINEE: usize = 14;

struct Piece {
    position: Vec2,
    /// Décalage du flottement, pour que les pièces ne bougent pas toutes ensemble.
    phase: f32,
}

struct Eclat {
    position: Vec2,
    vitesse: Vec2,
    vie: f32,
    duree: f32,
    rayon: f32,
}

struct Etoile {
    position: Vec2,
    rayon: f32,
    phase: f32,
}

struct Jeu {
    balle: Vec2,
    trainee: Vec<Vec2>,
    pieces: Vec<Piece>,
    eclats: Vec<Eclat>,
    etoiles: Vec<Etoile>,
    score: i32,
    pieces_ramassees: i32,
    victoire: bool,
    temps: f32,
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
            return Piece {
                position,
                phase: rand::gen_range(0.0, std::f32::consts::TAU),
            };
        }
    }
}

impl Piece {
    /// La pièce oscille un peu autour de sa position réelle.
    fn position_affichee(&self, temps: f32) -> Vec2 {
        self.position + vec2(0.0, (temps * 2.4 + self.phase).sin() * 6.0)
    }
}

impl Jeu {
    fn nouveau() -> Self {
        let mut etoiles = Vec::with_capacity(48);
        for _ in 0..48 {
            etoiles.push(Etoile {
                position: vec2(
                    rand::gen_range(0.0, largeur()),
                    rand::gen_range(0.0, hauteur()),
                ),
                rayon: rand::gen_range(0.8, 2.2),
                phase: rand::gen_range(0.0, std::f32::consts::TAU),
            });
        }

        let mut jeu = Self {
            balle: vec2(largeur() / 2.0, hauteur() / 2.0),
            trainee: Vec::new(),
            pieces: Vec::new(),
            eclats: Vec::new(),
            etoiles,
            score: 0,
            pieces_ramassees: 0,
            victoire: false,
            temps: 0.0,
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

    fn eclater(&mut self, position: Vec2) {
        for _ in 0..12 {
            let angle = rand::gen_range(0.0, std::f32::consts::TAU);
            let vitesse = rand::gen_range(70.0, 210.0);
            let duree = rand::gen_range(0.28, 0.5);
            self.eclats.push(Eclat {
                position,
                vitesse: vec2(angle.cos(), angle.sin()) * vitesse,
                vie: duree,
                duree,
                rayon: rand::gen_range(2.5, 6.0),
            });
        }
    }

    fn mettre_a_jour_eclats(&mut self, dt: f32) {
        for eclat in &mut self.eclats {
            eclat.vie -= dt;
            eclat.position += eclat.vitesse * dt;
            eclat.vitesse *= 0.98;
        }
        self.eclats.retain(|eclat| eclat.vie > 0.0);
    }

    fn mettre_a_jour(&mut self, dt: f32) {
        self.temps += dt;
        self.mettre_a_jour_eclats(dt);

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

        let assez_loin = self
            .trainee
            .last()
            .map(|point| point.distance(self.balle) > 5.0)
            .unwrap_or(true);
        if assez_loin {
            self.trainee.push(self.balle);
            if self.trainee.len() > LONGUEUR_TRAINEE {
                self.trainee.remove(0);
            }
        } else if !self.trainee.is_empty() {
            // À l'arrêt, la traînée se dissipe au lieu de rester collée.
            self.trainee.remove(0);
        }

        let mut index = 0;
        while index < self.pieces.len() {
            let position = self.pieces[index].position_affichee(self.temps);
            let touche = self.balle.distance(position) < RAYON_BALLE + RAYON_PIECE;
            if touche {
                self.eclater(position);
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

    fn dessiner_fond(&self) {
        let bandes = 30;
        let hauteur_bande = hauteur() / bandes as f32;
        for index in 0..bandes {
            let t = index as f32 / (bandes - 1) as f32;
            let couleur = Color::from_rgba(
                (16.0 + t * 22.0) as u8,
                (20.0 + t * 24.0) as u8,
                (52.0 + t * 36.0) as u8,
                255,
            );
            draw_rectangle(0.0, index as f32 * hauteur_bande, largeur(), hauteur_bande + 1.0, couleur);
        }

        for etoile in &self.etoiles {
            let eclat = 0.35 + 0.65 * ((self.temps * 1.3 + etoile.phase).sin() * 0.5 + 0.5);
            draw_circle(
                etoile.position.x,
                etoile.position.y,
                etoile.rayon,
                Color::new(0.78, 0.86, 1.0, 0.35 * eclat),
            );
        }
    }

    fn dessiner(&self) {
        self.dessiner_fond();

        for piece in &self.pieces {
            let position = piece.position_affichee(self.temps);
            draw_circle(
                position.x,
                position.y + 3.0,
                RAYON_PIECE,
                Color::new(0.05, 0.12, 0.1, 0.35),
            );
            draw_circle(
                position.x,
                position.y,
                RAYON_PIECE,
                Color::from_rgba(46, 184, 110, 255),
            );
            draw_circle_lines(position.x, position.y, RAYON_PIECE - 2.0, 2.0, Color::from_rgba(186, 240, 170, 180));
            draw_circle(
                position.x - 4.0,
                position.y - 4.0,
                RAYON_PIECE * 0.32,
                Color::from_rgba(214, 255, 196, 230),
            );
        }

        for eclat in &self.eclats {
            let alpha = (eclat.vie / eclat.duree).clamp(0.0, 1.0);
            draw_circle(
                eclat.position.x,
                eclat.position.y,
                eclat.rayon,
                Color::new(0.65, 0.95, 0.55, alpha),
            );
        }

        let points = self.trainee.len();
        for (index, point) in self.trainee.iter().enumerate() {
            let progression = (index + 1) as f32 / points as f32;
            draw_circle(
                point.x,
                point.y,
                RAYON_BALLE * (0.28 + 0.55 * progression),
                Color::new(1.0, 0.78, 0.22, 0.08 + 0.18 * progression),
            );
        }

        draw_circle(self.balle.x, self.balle.y, RAYON_BALLE, GOLD);
        draw_circle(
            self.balle.x - 6.0,
            self.balle.y - 7.0,
            RAYON_BALLE * 0.28,
            Color::new(1.0, 1.0, 0.82, 0.85),
        );

        draw_text(&format!("Score : {}", self.score), 18.0, 36.0, 32.0, WHITE);

        let reste = PIECES_POUR_GAGNER - self.pieces_ramassees;
        let progression = if self.victoire {
            "Toutes les pièces sont ramassées".to_owned()
        } else {
            format!("Pièces restantes : {reste}")
        };
        draw_text(&progression, 18.0, 64.0, 22.0, Color::from_rgba(198, 210, 230, 255));

        let instructions = "Flèches : déplacer     R : recommencer     Échap : quitter";
        let taille_instructions = 22.0;
        let mesure = measure_text(instructions, None, taille_instructions as u16, 1.0);
        draw_text(
            instructions,
            (largeur() - mesure.width) / 2.0,
            hauteur() - 22.0,
            taille_instructions,
            Color::from_rgba(198, 208, 224, 255),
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

        let dt = get_frame_time().clamp(0.0, 1.0 / 30.0);
        jeu.mettre_a_jour(dt);
        jeu.dessiner();
        next_frame().await;
    }
}
