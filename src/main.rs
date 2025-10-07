/*
 * =====================================================================================
 *
 *       Filename:  main.rs
 *
 *    Description:  Jeu de Morpion (Tic-Tac-Toe) en terminal
 *
 *        Author:  VIRY Brandon
 *
 * =====================================================================================
 */
// Importations des modules nécessaires pour l'interface terminal et la gestion des événements
use crossterm::{
    ExecutableCommand, cursor,
    event::{self, Event, KeyCode, KeyEvent},
    queue,
    style::{self, Color, Print, Stylize},
    terminal::{self, ClearType},
};
use std::io::{Result, Write, stdout};

/// Énumération représentant les deux joueurs du jeu
/// Implémente Debug, Clone, Copy et PartialEq pour faciliter la manipulation
#[derive(Debug, Clone, Copy, PartialEq)]
enum Player {
    X,
    O,
}

impl Player {
    /// Change le joueur actuel pour l'autre
    /// Pattern matching fonctionnel pour une transition d'état explicite
    fn toggle(&self) -> Self {
        match self {
            Player::X => Player::O,
            Player::O => Player::X,
        }
    }

    /// Retourne le symbole visuel associé au joueur
    fn symbol(&self) -> char {
        match self {
            Player::X => 'X',
            Player::O => 'O',
        }
    }

    /// Définit la couleur d'affichage pour chaque joueur
    /// Améliore l'expérience visuelle et la distinction des joueurs
    fn color(&self) -> Color {
        match self {
            Player::X => Color::Cyan,
            Player::O => Color::Magenta,
        }
    }
}

/// Structure principale gérant l'état complet du jeu
/// Centralise toutes les données nécessaires au fonctionnement
#[derive(Debug)]
struct Game {
    board: [[Option<Player>; 3]; 3], // Grille 3x3 avec Option pour gérer les cases vides
    current_player: Player,          // Joueur dont c'est le tour
    cursor_pos: (usize, usize),      // Position du curseur pour l'interaction
    game_over: bool,                 // Flag indiquant la fin de partie
    winner: Option<Player>,          // Option pour stocker le gagnant potentiel
}

impl Game {
    /// Initialise une nouvelle instance de jeu avec des valeurs par défaut
    /// Positionne le curseur au centre pour une meilleure UX
    fn new() -> Self {
        Self {
            board: [[None; 3]; 3],
            current_player: Player::X,
            cursor_pos: (1, 1),
            game_over: false,
            winner: None,
        }
    }

    /// Exécute un mouvement à la position du curseur
    /// Retourne true si le mouvement a été effectué, false sinon
    /// Gère automatiquement la transition de tour et la vérification de victoire
    fn make_move(&mut self) -> bool {
        let (row, col) = self.cursor_pos;
        if self.board[row][col].is_none() {
            self.board[row][col] = Some(self.current_player);

            // Vérification des conditions de fin de partie
            if let Some(winner) = self.check_winner() {
                self.game_over = true;
                self.winner = Some(winner);
            } else if self.is_board_full() {
                self.game_over = true;
            } else {
                self.current_player = self.current_player.toggle();
            }
            true
        } else {
            false
        }
    }

    /// Vérifie si un joueur a gagné selon les règles du morpion
    /// Analyse les lignes, colonnes et diagonales
    /// Retourne Some(Player) en cas de victoire, None sinon
    fn check_winner(&self) -> Option<Player> {
        // Vérification des lignes horizontales
        for row in 0..3 {
            if self.board[row][0].is_some()
                && self.board[row][0] == self.board[row][1]
                && self.board[row][1] == self.board[row][2]
            {
                return self.board[row][0];
            }
        }

        // Vérification des colonnes verticales
        for col in 0..3 {
            if self.board[0][col].is_some()
                && self.board[0][col] == self.board[1][col]
                && self.board[1][col] == self.board[2][col]
            {
                return self.board[0][col];
            }
        }

        // Vérification des diagonales (principale et secondaire)
        if self.board[0][0].is_some()
            && self.board[0][0] == self.board[1][1]
            && self.board[1][1] == self.board[2][2]
        {
            return self.board[0][0];
        }

        if self.board[0][2].is_some()
            && self.board[0][2] == self.board[1][1]
            && self.board[1][1] == self.board[2][0]
        {
            return self.board[0][2];
        }

        None
    }

    /// Détermine si la grille est complètement remplie
    /// Utilise des itérateurs fonctionnels pour une vérification concise
    fn is_board_full(&self) -> bool {
        self.board
            .iter()
            .all(|row| row.iter().all(|cell| cell.is_some()))
    }

    /// Déplace le curseur selon la direction donnée
    /// Implémente un wrapping pour un mouvement circulaire sur la grille
    /// Supporte multiples schémas de contrôle (flèches, WASD, HJKL)
    fn move_cursor(&mut self, direction: KeyCode) {
        let (row, col) = self.cursor_pos;
        self.cursor_pos = match direction {
            KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('k') => ((row + 2) % 3, col),
            KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('j') => ((row + 1) % 3, col),
            KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('h') => (row, (col + 2) % 3),
            KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('l') => (row, (col + 1) % 3),
            _ => (row, col),
        };
    }

    /// Réinitialise l'état du jeu pour une nouvelle partie
    /// Conserve les paramètres de base pour une cohérence
    fn reset(&mut self) {
        self.board = [[None; 3]; 3];
        self.current_player = Player::X;
        self.cursor_pos = (1, 1);
        self.game_over = false;
        self.winner = None;
    }
}

/// Fonction de rendu de l'interface graphique dans le terminal
/// Utilise le pattern builder de crossterm pour une construction efficace
fn draw_board(game: &Game) -> Result<()> {
    let mut stdout = stdout();

    // Nettoyage et positionnement du curseur en début de rendu
    queue!(
        stdout,
        terminal::Clear(ClearType::All),
        cursor::MoveTo(0, 0),
    )?;

    // Affichage du titre avec mise en forme
    queue!(
        stdout,
        Print("╔════════════════════════════╗\n\r".cyan().bold()),
        Print("║     ".cyan().bold()),
        Print("MORPION (TIC-TAC-TOE)".white().bold()),
        Print("     ║\n\r".cyan().bold()),
        Print("╚════════════════════════════╝\n\r\n\r".cyan().bold()),
    )?;

    // Affichage du statut du jeu (joueur actuel, gagnant ou match nul)
    if !game.game_over {
        queue!(
            stdout,
            Print("  Joueur actuel: "),
            style::SetForegroundColor(game.current_player.color()),
            Print(format!("{}\n\r\n\r", game.current_player.symbol())),
            style::ResetColor,
        )?;
    } else if let Some(winner) = game.winner {
        queue!(
            stdout,
            Print("  🎉 Gagnant: "),
            style::SetForegroundColor(winner.color()),
            Print(format!("{}", winner.symbol())),
            style::ResetColor,
            Print(" 🎉\n\r\n\r"),
        )?;
    } else {
        queue!(stdout, Print("  Match nul!\n\r\n\r"))?;
    }

    // Rendu de la grille de jeu avec curseur interactif
    for row in 0..3 {
        queue!(stdout, Print("       "))?;
        for col in 0..3 {
            let is_cursor = game.cursor_pos == (row, col);

            // Affichage du curseur si positionné et jeu non terminé
            if is_cursor && !game.game_over {
                queue!(stdout, Print("[".yellow()))?;
            } else {
                queue!(stdout, Print(" "))?;
            }

            // Affichage du symbole du joueur ou case vide
            match game.board[row][col] {
                Some(player) => {
                    queue!(
                        stdout,
                        style::SetForegroundColor(player.color()),
                        Print(player.symbol()),
                        style::ResetColor,
                    )?;
                }
                None => {
                    queue!(stdout, Print(" "))?;
                }
            }

            // Fermeture du curseur
            if is_cursor && !game.game_over {
                queue!(stdout, Print("]".yellow()))?;
            } else {
                queue!(stdout, Print(" "))?;
            }

            // Séparateurs verticaux entre colonnes
            if col < 2 {
                queue!(stdout, Print("│".dark_grey()))?;
            }
        }
        queue!(stdout, Print("\n\r"))?;

        // Séparateurs horizontaux entre lignes
        if row < 2 {
            queue!(stdout, Print("       ───┼───┼───\n\r".dark_grey()))?;
        }
    }

    // Affichage des contrôles pour l'utilisateur
    queue!(
        stdout,
        Print("\n\r\n\r"),
        Print("  Contrôles:\n\r".yellow()),
        Print("    Flèches/WASD/HJKL : Déplacer\n\r".dark_grey()),
        Print("    Espace/Entrée     : Jouer\n\r".dark_grey()),
        Print("    R                 : Recommencer\n\r".dark_grey()),
        Print("    Q/Echap           : Quitter\n\r".dark_grey()),
    )?;

    stdout.flush()?;
    Ok(())
}

/// Point d'entrée principal de l'application
/// Configure le terminal en mode raw et gère la boucle de jeu
fn main() -> Result<()> {
    let mut stdout = stdout();

    // Configuration initiale du terminal pour le jeu
    terminal::enable_raw_mode()?;
    stdout.execute(terminal::EnterAlternateScreen)?;
    stdout.execute(cursor::Hide)?;

    let mut game = Game::new();
    draw_board(&game)?;

    // Boucle principale de gestion des événements
    loop {
        if let Event::Key(KeyEvent { code, .. }) = event::read()? {
            match code {
                // Gestion de la sortie du programme
                KeyCode::Char('q') | KeyCode::Esc => break,

                // Réinitialisation du jeu
                KeyCode::Char('r') => {
                    game.reset();
                    draw_board(&game)?;
                }

                // Mouvements du curseur (multiples schémas supportés)
                KeyCode::Up
                | KeyCode::Down
                | KeyCode::Left
                | KeyCode::Right
                | KeyCode::Char('w')
                | KeyCode::Char('s')
                | KeyCode::Char('a')
                | KeyCode::Char('d')
                | KeyCode::Char('h')
                | KeyCode::Char('j')
                | KeyCode::Char('k')
                | KeyCode::Char('l') => {
                    if !game.game_over {
                        game.move_cursor(code);
                        draw_board(&game)?;
                    }
                }

                // Validation d'un mouvement
                KeyCode::Enter | KeyCode::Char(' ') => {
                    if !game.game_over {
                        game.make_move();
                        draw_board(&game)?;
                    }
                }

                // Ignorer les autres touches
                _ => {}
            }
        }
    }

    // Restauration de l'état initial du terminal
    stdout.execute(cursor::Show)?;
    stdout.execute(terminal::LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;

    Ok(())
}
