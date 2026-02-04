use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn guess_logic() {
   
    println!("Guess a number!");

    let secret_num = rand::thread_rng().gen_range(1..=100);
    
    loop {
        let mut input = String::new();

        println!("Enter a number to guess");
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read a line!");

        let input: u32 = match input.trim().parse() {
                Ok(num) => num,
                Err(_) => continue,
            };

        match input.cmp(&secret_num) {
            Ordering::Less => println!("Too small!"),
            Ordering::Equal => {
                        println!("You win!");
                        break;
                }
            Ordering::Greater => println!("Too big!"),
        }
    }
}

fn main() {

     println!("Welcome to guess game!");

     'game_loop: loop{
        println!("1.Enter game 2.View Stats 3. Reset Stats 4.Exit");
        
        let mut opt = String::new();

        io::stdin()
            .read_line(&mut opt)
            .expect("Failed to read a line");

        let opt: u32 = match opt.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match opt {
            1 => guess_logic(),
            2 => println!("The stats are "),
            3 => println!("The stats are reset !"),
            4 => break 'game_loop,
            0 | 5..=u32::MAX => println!("Invalid Option !"),

        }
    }
       
}
