use std::io;
use rand::Rng;
use std::cmp::Ordering;
use once_cell::sync::Lazy;
use std::sync::Mutex;


static USER_STATS: Lazy<Mutex<Vec<u32>>> = Lazy::new(|| Mutex::new(Vec::new()));

fn save_stats(guess: &u32) {
    USER_STATS.lock().unwrap().push(*guess);
}

fn view_stats() {
    let stats = USER_STATS.lock().unwrap();

    if stats.is_empty() {
        println!("No stats yet!");
    } else {
        println!("User stats: {:?}", *stats);
    }
}

fn reset_stats() {
    USER_STATS.lock().unwrap().clear();
    println!("Stats have been reset!");
}


fn guess_logic() -> u32 {
   
    println!("Guess a number!");

    let secret_num = rand::thread_rng().gen_range(1..=100);
    
    let mut counter = 0;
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

        counter += 1;
        match input.cmp(&secret_num) {
            Ordering::Less => println!("Too small!"),
            Ordering::Equal => {
                        println!("You win");
                        break counter;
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
            1 => {
                let player_score = guess_logic();
                save_stats(&player_score);
            }
            2 => view_stats(),
            3 => reset_stats(),
            4 => break 'game_loop,
            0 | 5..=u32::MAX => println!("Invalid Option !"),

        }
    }
       
}
