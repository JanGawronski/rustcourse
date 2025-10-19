const SIZE: usize = 3;

fn print_board(board: &[[char; SIZE]; SIZE]) {
    let print_row = |row: &[char; SIZE]| {
        print!("{} ", row[0]);
        for cell in row[1..SIZE].iter() {
            print!("| {}", cell);
        }
        println!();
    };
       
    for row in board[..SIZE - 1].iter() {
        print_row(row);
        println!("{}", "-".repeat(5 + (SIZE - 2) * 4));
    }

    print_row(&board[SIZE-1]);
}

fn get_move(board: &[[char; SIZE]; SIZE]) -> (usize, usize) {
    loop {
        println!("Enter your move: ");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        let coords = input.chars().nth(0).unwrap().to_digit(10);

        if coords == None {
            println!("Invalid input. Please enter a number.");
            continue;
        }
        let coords = coords.unwrap() as usize;

        if coords < 1 || coords > SIZE * SIZE {
            println!("Invalid input. Please enter a number between 1 and {}.", SIZE * SIZE);
            continue;
        }
        
        let (row, col) = ((coords - 1) / SIZE, (coords - 1) % SIZE);

        if board[row][col] == 'X' || board[row][col] == 'O' {
            println!("Cell already taken. Please choose another one.");
            continue;
        }

        return (row, col)
    }
}

fn has_won(board: &[[char; SIZE]; SIZE], player: char) -> bool {
    for i in 0..SIZE {
        if (0..SIZE).all(|j| board[i][j] == player) {
            return true;
        }
        if (0..SIZE).all(|j| board[j][i] == player) {
            return true;
        }
    }

    if (0..SIZE).all(|i| board[i][i] == player) {
        return true;
    }

    if (0..SIZE).all(|i| board[i][SIZE - 1 - i] == player) {
        return true;
    }

    false
}

fn is_full(board: &[[char; SIZE]; SIZE]) -> bool {
    board.iter().all(|row| row.iter().all(|cell| *cell == 'X' || *cell == 'O'))
}

fn start_game(x_for_player_1: bool) {
    let mut board = [[' '; SIZE]; SIZE];
    let mut player = if x_for_player_1 { 'X' } else { 'O' };

    loop {
        print_board(&board);
        let (row, col) = get_move(&board);
        board[row][col] = player;

        if has_won(&board, player) {
            print_board(&board);
            println!("Player {} has won!", player);
            break;
        }

        if is_full(&board) {
            print_board(&board);
            println!("It's a draw!");
            break;
        }

        player = if player == 'X' { 'O' } else { 'X' };
    }
}

fn main() {
    loop {
        let x_for_player_1 = {
            println!("Do you want start with X? (y/n) ");
            let mut input = String::new();
            std::io::stdin().read_line(&mut input).unwrap();
            let input = input.chars().nth(0).unwrap();
            input == 'y' || input == 'Y' 
        };

        start_game(x_for_player_1);
        println!("Do you want to play again? (y/n)");
        let mut input = String::new();
        std::io::stdin().read_line(&mut input).unwrap();
        let input = input.chars().nth(0).unwrap();
        if input != 'y' && input != 'Y' {
            break;
        }
    }
    
}
