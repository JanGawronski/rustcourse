const SIZE: usize = 9;

fn check_sudoku(board: [[u8; SIZE]; SIZE]) -> bool {
    let mut distinct: u64;
    for i in 0..SIZE {
        distinct = 0;
        for j in 0..SIZE {
            distinct |= 1 << board[i][j];
        }
        if distinct != (1 << (SIZE + 1)) - 2 {
            return false;
        }
    }
    
    for i in 0..SIZE {
        distinct = 0;
        for j in 0..SIZE {
            distinct |= 1 << board[j][i];
        }
        if distinct != (1 << (SIZE + 1)) - 2 {
            return false;
        }
    }

    for i in 0..SIZE {
        distinct = 0;
        for j in 0..SIZE {
            distinct |= 1 << board[i / 3 * 3 + j / 3][i % 3 * 3 + j % 3];
        }
        if distinct != (1 << (SIZE + 1)) - 2 {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
 
    #[test]
    fn test_incorrect() {
        let board = [
            [5, 3, 0, 0, 7, 0, 0, 0, 0],
            [6, 0, 0, 1, 9, 5, 0, 0, 0],
            [0, 9, 8, 0, 0, 0, 0, 6, 0],
            [8, 0, 0, 0, 6, 0, 0, 0, 3],
            [4, 0, 0, 8, 0, 3, 0, 0, 1],
            [7, 0, 0, 0, 2, 0, 0, 0, 6],
            [0, 6, 0, 0, 0, 0, 2, 8, 0],
            [0, 0, 0, 4, 1, 9, 0, 0, 5],
            [0, 0, 0, 0, 8, 0, 0, 7, 9]
        ];
        assert!(!check_sudoku(board));
    }

    #[test]
    fn test_correct() {
        let board = [
            [5, 3, 4, 6, 7, 8, 9, 1, 2],
            [6, 7, 2, 1, 9, 5, 3, 4, 8],
            [1, 9, 8, 3, 4, 2, 5, 6, 7],
            [8, 5, 9, 7, 6, 1, 4, 2, 3],
            [4, 2, 6, 8, 5, 3, 7, 9, 1],
            [7, 1, 3, 9, 2, 4, 8, 5, 6],
            [9, 6, 1, 5, 3, 7, 2, 8, 4],
            [2, 8, 7, 4, 1, 9, 6, 3, 5],
            [3, 4, 5, 2, 8, 6, 1, 7, 9]
        ];
        assert!(check_sudoku(board));
    }
}

fn main() {
    let board = [
        [5, 3, 0, 0, 7, 0, 0, 0, 0],
        [6, 0, 0, 1, 9, 5, 0, 0, 0],
        [0, 9, 8, 0, 0, 0, 0, 6, 0],
        [8, 0, 0, 0, 6, 0, 0, 0, 3],
        [4, 0, 0, 8, 0, 3, 0, 0, 1],
        [7, 0, 0, 0, 2, 0, 0, 0, 6],
        [0, 6, 0, 0, 0, 0, 2, 8, 0],
        [0, 0, 0, 4, 1, 9, 0, 0, 5],
        [0, 0, 0, 0, 8, 0, 0, 7, 9]
    ];
    if check_sudoku(board) {
        println!("Sudoku is correct");
    } else {
        println!("Sudoku is incorrect");
    }
}