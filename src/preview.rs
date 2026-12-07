//! Fixed visual qualification fixtures, not a game or rules engine.
//! Values are deliberately synthetic and must never be presented as benchmark results.
pub const VIEW_ACTIONS: [(&str, &str); 4] = [
    ("games", "Game table"),
    ("chart", "Chart preview"),
    ("board", "Board preview"),
    ("settings", "Settings"),
];
pub const BOARD_ACTIONS: [(&str, &str); 3] = [
    ("flip", "Flip board"),
    ("position", "Next position"),
    ("reset-board", "Reset board"),
];
pub const CHART: [(&str, u32); 4] = [
    ("Import", 80),
    ("Export", 55),
    ("Search", 30),
    ("Index", 65),
];
const INITIAL: [&str; 8] = [
    "rnbqkbnr", "pppppppp", "........", "........", "........", "........", "PPPPPPPP", "RNBQKBNR",
];
const AFTER_E4: [&str; 8] = [
    "rnbqkbnr", "pppppppp", "........", "........", "....P...", "........", "PPPP.PPP", "RNBQKBNR",
];
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Games,
    Chart,
    Board,
    Settings,
}
impl View {
    pub fn name(self) -> &'static str {
        match self {
            Self::Games => "games",
            Self::Chart => "chart",
            Self::Board => "board",
            Self::Settings => "settings",
        }
    }
}
#[derive(Default)]
pub struct Preview {
    view: View,
    flipped: bool,
    second: bool,
    selected: Option<usize>,
}
fn piece(code: u8) -> (&'static str, &'static str) {
    match code {
        b'P' => ("♙", "White pawn"),
        b'N' => ("♘", "White knight"),
        b'B' => ("♗", "White bishop"),
        b'R' => ("♖", "White rook"),
        b'Q' => ("♕", "White queen"),
        b'K' => ("♔", "White king"),
        b'p' => ("♟", "Black pawn"),
        b'n' => ("♞", "Black knight"),
        b'b' => ("♝", "Black bishop"),
        b'r' => ("♜", "Black rook"),
        b'q' => ("♛", "Black queen"),
        b'k' => ("♚", "Black king"),
        _ => ("·", "Empty"),
    }
}
impl Preview {
    pub fn view(&self) -> View {
        self.view
    }
    pub fn action(&mut self, action: &str) -> bool {
        match action {
            "games" => self.view = View::Games,
            "chart" => self.view = View::Chart,
            "board" => self.view = View::Board,
            "settings" => self.view = View::Settings,
            "flip" => self.flipped = !self.flipped,
            "position" => self.second = !self.second,
            "reset-board" => {
                self.flipped = false;
                self.second = false;
                self.selected = None;
            }
            _ if action.starts_with("square:") => {
                if let Ok(i) = action[7..].parse::<usize>()
                    && i < 64
                {
                    self.selected = Some(if self.flipped { 63 - i } else { i });
                }
            }
            _ => return false,
        }
        true
    }
    pub fn square(&self, display: usize) -> (String, String) {
        if display >= 64 {
            return (String::new(), String::new());
        }
        let i = if self.flipped { 63 - display } else { display };
        self.at(i)
    }
    fn at(&self, i: usize) -> (String, String) {
        let board = if self.second { &AFTER_E4 } else { &INITIAL };
        let (symbol, name) = piece(board[i / 8].as_bytes()[i % 8]);
        let coordinate = format!("{}{}", (b'a' + (i % 8) as u8) as char, 8 - i / 8);
        (
            format!("{coordinate} {symbol}"),
            format!("{coordinate}, {name}"),
        )
    }
    pub fn description(&self) -> String {
        let position = if self.second {
            "Position after 1. e4; Black to move"
        } else {
            "Starting position; White to move"
        };
        let orientation = if self.flipped {
            "Black at bottom"
        } else {
            "White at bottom"
        };
        let selected = self
            .selected
            .map(|i| self.at(i).1)
            .unwrap_or_else(|| "No square selected".into());
        format!("{position}. {orientation}. {selected}.")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_board_navigation() {
        let mut p = Preview::default();
        assert_eq!(p.square(0).1, "a8, Black rook");
        p.action("square:0");
        p.action("flip");
        assert_eq!(p.square(63).1, "a8, Black rook");
        assert!(p.description().contains("a8, Black rook"));
        p.action("reset-board");
        p.action("position");
        assert_eq!(p.square(36).1, "e4, White pawn");
        assert_eq!(p.square(52).1, "e2, Empty");
    }
}
