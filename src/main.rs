use std::io;

fn draw(x: i32, y: i32) {
    for _ in 0..y {
        for _ in 0..x {
            print!("* ");
        }
        println!();
    }
}

fn wait_enter(msg: &str) {
    println!("{}", msg);
    let mut _input = String::new();
    io::stdin().read_line(&mut _input).unwrap();
}

fn read_choice() -> i32 {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().parse::<i32>().unwrap_or(-1)
}

fn main() {
    let mut x: i32 = 5;
    let mut y: i32 = 5;

    println!("Welcome!");
    draw(x, y);

    wait_enter("Press Enter to continue...");

    loop {
        println!("\nx: {}, y: {}", x, y);
        println!("1. Increase width");
        println!("2. Decrease width");
        println!("3. Increase height");
        println!("4. Decrease height");
        println!("5. Exit");
        println!("6. Draw square");

        let choice = read_choice();

        match choice {
            1 => x += 1,
            2 => x -= 1,
            3 => y += 1,
            4 => y -= 1,
            5 => break,
            6 => {
                draw(x, y);
                wait_enter("Press Enter to continue...");
            }
            _ => println!("Invalid choice"),
        }
    }
}
