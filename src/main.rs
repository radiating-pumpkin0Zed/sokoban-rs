fn create_grid(map: &[&str]) -> Vec<Vec<char>> {
    let mut grid: Vec<Vec<char>> = Vec::new();
    for row in map {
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

fn find_player(grid: &[Vec<char>]) -> (usize, usize) {
    for i in 0..grid.len() {
        for j in 0..grid[i].len() {
            if grid[i][j] == '@' {
                return (i, j);
            }
        }
    }
    return (0, 0);
}

fn main() {
    let developer: &str = "Zed";
    let level: u32 = 1;
    let mut moves: u32 = 0;
    let completed: bool = false;

    println!("====================");
    println!("   SOKOBAN          ");
    println!("====================");
    println!("Developer: {developer}");
    println!("Level: {level}");
    println!("Moves: {moves}");
    println!("Completed: {completed}");
    println!("====================");

    for _ in 0..3 {
        println!("Player moved!");
        moves += 1;
    }

    let map: [&str; 5] = ["######", "#    #", "# @$ #", "#  . #", "######"];

    let grid = create_grid(&map);
    render_grid(&grid);

    let player_pos = find_player(&grid);

    println!("Player position: {:?}", player_pos); //debug specifier used to display the tuple directly

    println!("Total moves: {moves}");
    println!("====================");
}

// Ownership and Borrowing
// let a = something then b = a means that b has the ownership now and we can't access a now
// use b = &a now it is borrowing we can still access a

// use &mut a if you want the permission to modify too
// for read only functions we use grid: &[Vec<char>]
