fn create_grid(levels: &[&str]) -> Vec<Vec<char>> {
    let mut grid: Vec<Vec<char>> = Vec::new();
    for row in levels {
        let cells: Vec<char> = row.chars().collect();
        grid.push(cells);
    }
    return grid;
}

fn render_grid(grid: &[Vec<char>]) {
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            print!("{}", grid[i][j]);
        }
        println!();
    }
}

fn find_player(grid: &[Vec<char>]) -> Option<(usize, usize)> {
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] == '@' || grid[i][j] == '+' {
                return Some((i, j));
            }
        }
    }
    None
}

fn increment_moves(game: &mut Game) {
    game.moves += 1;
}

enum Direction {
    Up,
    Down,
    Left,
    Right,
}

fn direction_offset(direction: Direction) -> (isize, isize) {
    match direction {
        Direction::Up => (-1, 0),
        Direction::Down => (1, 0),
        Direction::Left => (0, -1),
        Direction::Right => (0, 1),
    }
}

fn move_player(game: &mut Game, direction: Direction) {
    // extract the currect cooedinates
    let (row, col) = game.player_pos;
    // Obtain direction offsets
    let (dr, dc) = direction_offset(direction);
    // Calculation of new coordinates
    let new_row = row as isize + dr;
    let new_col = col as isize + dc;
    // boundary condition
    if new_row < 0 || new_col < 0 {
        return;
    }

    let new_row = new_row as usize; // variable shadowing
    let new_col = new_col as usize;

    if new_row >= game.grid.len() || new_col >= game.grid[new_row].len() {
        return;
    }

    // if destination is empty?
    if game.grid[new_row][new_col] == ' ' || game.grid[new_row][new_col] == '.' {
        game.grid[row][col] = if game.grid[row][col] == '+' { '.' } else { ' ' };
        game.grid[new_row][new_col] = if game.grid[new_row][new_col] == ' ' {
            '@'
        } else {
            '+'
        };
        game.player_pos = (new_row, new_col);
        increment_moves(game);
    } else if game.grid[new_row][new_col] == '$' || game.grid[new_row][new_col] == '*' {
        let (box_row, box_col) = (new_row as isize + dr, new_col as isize + dc);

        if box_row < 0 || box_col < 0 {
            return;
        }

        let (box_row, box_col) = (box_row as usize, box_col as usize);

        if box_row >= game.grid.len() || box_col >= game.grid[box_row].len() {
            return;
        }

        let destination = game.grid[box_row][box_col];
        if destination != ' ' && destination != '.' {
            return;
        }

        game.grid[row][col] = if game.grid[row][col] == '+' { '.' } else { ' ' };

        game.grid[new_row][new_col] = if game.grid[new_row][new_col] == '*' {
            '+'
        } else {
            '@'
        };

        game.grid[box_row][box_col] = if destination == '.' { '*' } else { '$' };

        game.player_pos = (new_row, new_col);
        increment_moves(game);
    }
}

fn parse_direction(command: &str) -> Option<Direction> {
    match command {
        "w" | "W" => Some(Direction::Up),
        "a" | "A" => Some(Direction::Left),
        "s" | "S" => Some(Direction::Down),
        "d" | "D" => Some(Direction::Right),
        _ => None,
    }
}

fn check_victory(grid: &[Vec<char>]) -> bool {
    let mut star_count: u32 = 0;
    for row in 0..grid.len() {
        for col in 0..grid[row].len() {
            if grid[row][col] == '$' || grid[row][col] == '.' || grid[row][col] == '+' {
                return false;
            } else if grid[row][col] == '*' {
                star_count += 1;
            }
        }
    }
    star_count >= 1
}

fn load_level(map: &[&str], level: u32) -> Option<Game> {
    let grid = create_grid(map);
    let player_pos = match find_player(&grid) {
        Some(pos) => pos,
        None => {
            println!("Error: Player not found!");
            return None;
        }
    };
    let game = Game {
        level,
        moves: 0,
        completed: false,
        grid,
        player_pos,
    };
    Some(game)
}

struct Game {
    level: u32,
    moves: u32,
    completed: bool,
    grid: Vec<Vec<char>>,
    player_pos: (usize, usize),
}

use std::io;

fn main() {

    let levels: &[&[&str]] = &[
        &["######", "#    #", "# @$ #", "#  . #", "######"],
        &["########", "#  ##  #", "# @  $ #", "#  .   #", "########"],
        &[
            "##########",
            "##  ##   #",
            "#  #@  $ #",
            "#  #  .  #",
            "##########",
        ],
    ]; // nested slices

    let mut level_index: usize = 0;

    let mut game = match load_level(levels[level_index], 1) {
        Some(game) => game,
        None => return,
    };

    let developer: &str = "Zed";

    println!("====================");
    println!("   SOKOBAN          ");
    println!("====================");
    println!("Developer: {developer}");
    println!("Level: {}", game.level);
    println!("Moves: {}", game.moves);
    println!("Completed: {}", game.completed);
    println!("====================");

    loop {
        println!("moves before: {}", game.moves);

        render_grid(&game.grid);

        // taking an input, read_line returns a Result enum with ok and error..
        println!("Type the movement command (WASD): ");
        let mut input = String::new();
        let bytes_read = io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        if bytes_read == 0 {
            println!("End of input. Goodbye!");
            break;
        }

        let command = input.trim();

        if command.to_ascii_lowercase() == "q" {
            println!("Goodbye!");
            break;
        }

        println!("You entered: {:?}", command);

        match parse_direction(command) {
            Some(direction) => {
                move_player(&mut game, direction);
            }
            None => {
                println!("Invalid Command");
            }
        }

        println!("Player position: {:?}", game.player_pos); //debug specifier used to display the tuple/grid directly

        println!("Total moves after: {}", game.moves);

        game.completed = check_victory(&game.grid);

        if game.completed {
            render_grid(&game.grid);
            println!("LEVEL COMPLETE");
            level_index += 1;
            if level_index >= levels.len() { 
                println!("Hooray you won the game, hell yeah in {} moves", game.moves);
                println!("Congratulations, {developer}");
                return; 
            }
            game = match load_level(levels[level_index],(level_index + 1) as u32) {
                Some(game) => game,
                None => return,
            };
        }
        println!("====================");
    }
}
