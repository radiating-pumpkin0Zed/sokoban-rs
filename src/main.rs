fn main() {

    let developer : &str = "Zed";
    let level : u32 = 1;
    let mut moves : u32 = 0;
    let completed : bool = false;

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

    let map: [&str; 5] = [
        "######",
        "#    #",
        "# @$ #",
        "#  . #",
        "######"
    ];

    for row in &map {
        println!("{row}");
    }

    println!("Total moves: {moves}");
    println!("====================");

}
