#[derive(Debug)]
struct Position {
    x: u8,
    y: u8,
}

#[derive(PartialEq)]
enum Color {
    White,
    Black,
}

enum Chessman {
    Pawn { position: Position, color: Color },
    Knight { position: Position, color: Color },
    Bishop { position: Position, color: Color },
    Rook { position: Position, color: Color },
    Queen { position: Position, color: Color },
    King { position: Position, color: Color },
}

impl Chessman {
    fn move_to(&mut self, new_position: Position) -> bool {
        let can_move = match self {
            Chessman::Pawn { position, color} => {
                let move_distance = if *color == Color::White { 1 } else { -1 };
                (new_position.x == position.x) && (new_position.y as i8 == position.y as i8 + move_distance)
            }
            Chessman::Knight { position, .. } => {
                let dx = (new_position.x as i8 - position.x as i8).abs();
                let dy = (new_position.y as i8 - position.y as i8).abs();
                
                (dx == 2 && dy == 1) || (dx == 1 && dy == 2)
            }
            Chessman::Bishop { position, .. } => {
                let dx = (new_position.x as i8 - position.x as i8).abs();
                let dy = (new_position.y as i8 - position.y as i8).abs();
                
                dx == dy
            }
            Chessman::Rook { position, .. } => {
                new_position.x == position.x || new_position.y == position.y
            }
            Chessman::Queen { position, .. } => {
                let dx = (new_position.x as i8 - position.x as i8).abs();
                let dy = (new_position.y as i8 - position.y as i8).abs();
                
                dx == dy || new_position.x == position.x || new_position.y == position.y
            }
            Chessman::King { position, .. } => {
                let dx = (new_position.x as i8 - position.x as i8).abs();
                let dy = (new_position.y as i8 - position.y as i8).abs();
                
                dx <= 1 && dy <= 1
            }
        };
        if can_move {
            match self {
                Chessman::Pawn { position, .. } |
                Chessman::Knight { position, .. } |
                Chessman::Bishop { position, .. } |
                Chessman::Rook { position, .. } |
                Chessman::Queen { position, .. } |
                Chessman::King { position, .. } => {
                    *position = new_position;
                }
            }
        }
        can_move
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_pawn_move() {
        let mut pawn = Chessman::Pawn { position: Position { x: 1, y: 2 }, color: Color::White };
        assert!(pawn.move_to(Position { x: 1, y: 3 }));
        assert!(!pawn.move_to(Position { x: 1, y: 5 }));
    }

    #[test]
    fn test_knight_move() {
        let mut knight = Chessman::Knight { position: Position { x: 1, y: 1 }, color: Color::White };
        assert!(knight.move_to(Position { x: 2, y: 3 }));
        assert!(!knight.move_to(Position { x: 3, y: 3 }));
    }

    #[test]
    fn test_bishop_move() {
        let mut bishop = Chessman::Bishop { position: Position { x: 3, y: 3 }, color: Color::White };
        assert!(bishop.move_to(Position { x: 5, y: 5 }));
        assert!(!bishop.move_to(Position { x: 5, y: 4 }));
    }

    #[test]
    fn test_rook_move() {
        let mut rook = Chessman::Rook { position: Position { x: 4, y: 4 }, color: Color::White };
        assert!(rook.move_to(Position { x: 4, y: 7 }));
        assert!(!rook.move_to(Position { x: 5, y: 6 }));
    }

    #[test]
    fn test_queen_move() {
        let mut queen = Chessman::Queen { position: Position { x: 4, y: 4 }, color: Color::White };
        assert!(!queen.move_to(Position { x: 5, y: 6 }));
        assert!(queen.move_to(Position { x: 7, y: 7 }));
        assert!(queen.move_to(Position { x: 7, y: 1 }));
    }

    #[test]
    fn test_king_move() {
        let mut king = Chessman::King { position: Position { x: 5, y: 5 }, color: Color::White };
        assert!(!king.move_to(Position { x: 7, y: 7 }));
        assert!(king.move_to(Position { x: 6, y: 6 }));
    }
}