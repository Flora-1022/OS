/*
 * ========================================
 * FloraOS Application: Guess Number Game
 * ========================================
 * Purpose:  A simple number guessing game
 * Developer: AI Assistant
 * License:  MIT License
 * ========================================
 */

#![no_std]
#![no_main]

use core::panic::PanicInfo;
use lib;
use lib::println;

const MAX_ATTEMPTS: usize = 10;
const MIN_NUMBER: i32 = 1;
const MAX_NUMBER: i32 = 100;

struct GameState {
    target_number: i32,
    attempts: usize,
    best_score: usize,
    games_played: usize,
}

fn main() {
    println!("========================================");
    println!("        Guess Number Game");
    println!("========================================");
    println!("Game Rules:");
    println!("- System generates a random number between 1-100");
    println!("- You have {} attempts to guess the number", MAX_ATTEMPTS);
    println!("- After each guess, system will hint if number is too big or small");
    println!("- Goal is to guess correctly with minimum attempts");
    println!("========================================");
    
    let mut game = GameState {
        target_number: 0,
        attempts: 0,
        best_score: usize::MAX,
        games_played: 0,
    };
    
    loop {
        play_game(&mut game);
        
        println!("\nContinue game? (Press any key to continue, or wait 3 seconds)");
        // In actual system, keyboard input detection can be added here
        // For simplicity, we continue directly
        
        game.games_played += 1;
        if game.games_played >= 3 {
            println!("\nGame Over! Thanks for playing!");
            break;
        }
    }
}

fn play_game(game: &mut GameState) {
    // Generate random number (using simple pseudo-random algorithm)
    game.target_number = generate_random_number();
    game.attempts = 0;
    
    println!("\n=== New Game Started ===");
    println!("I have a number in mind, start guessing!");
    
    while game.attempts < MAX_ATTEMPTS {
        game.attempts += 1;
        let remaining = MAX_ATTEMPTS - game.attempts;
        
        println!("\nAttempt {} ({} remaining)", game.attempts, remaining);
        
        // Simulate user input (in actual system this would read keyboard input)
        let guess = simulate_user_input(game.attempts);
        
        if guess == game.target_number {
            println!("🎉 Congratulations! You guessed correctly!");
            println!("Correct answer is: {}", game.target_number);
            println!("You used {} attempts!", game.attempts);
            
            if game.attempts < game.best_score {
                game.best_score = game.attempts;
                println!("🏆 New Record! This is your best score!");
            } else if game.attempts == game.best_score {
                println!("🎯 Tied your best record!");
            }
            
            break;
        } else if game.attempts >= MAX_ATTEMPTS {
            println!("😔 Game Over! You've used all your attempts");
            println!("Correct answer is: {}", game.target_number);
        } else {
            if guess < game.target_number {
                println!("📈 Too small! Try a bigger number");
            } else {
                println!("📉 Too big! Try a smaller number");
            }
        }
    }
    
    println!("\n=== Game Statistics ===");
    println!("This game attempts: {}", game.attempts);
    println!("Best score: {}", if game.best_score == usize::MAX { "None" } else { 
        if game.best_score < 10 {
            match game.best_score {
                1 => "1",
                2 => "2",
                3 => "3",
                4 => "4",
                5 => "5",
                6 => "6",
                7 => "7",
                8 => "8",
                9 => "9",
                _ => "Unknown"
            }
        } else {
            "Multiple"
        }
    });
    println!("Games played: {}", game.games_played);
}

fn generate_random_number() -> i32 {
    // Use simple pseudo-random algorithm
    // In actual system, more complex random number generator can be used
    let mut seed = 42u32;
    for _ in 0..100 {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
    }
    let random = (seed % (MAX_NUMBER - MIN_NUMBER + 1) as u32) as i32;
    MIN_NUMBER + random
}

fn simulate_user_input(attempt: usize) -> i32 {
    // Simulate intelligent guessing strategy
    // In actual system, this would read user's keyboard input
    
    match attempt {
        1 => 50,  // First guess middle value
        2 => if generate_random_number() % 2 == 0 { 25 } else { 75 }, // Randomly choose upper or lower half
        3 => if generate_random_number() % 2 == 0 { 12 } else { 87 }, // Continue binary search
        4 => if generate_random_number() % 2 == 0 { 6 } else { 93 },  // Continue binary search
        5 => if generate_random_number() % 2 == 0 { 3 } else { 96 },  // Continue binary search
        6 => if generate_random_number() % 2 == 0 { 1 } else { 98 },  // Continue binary search
        7 => if generate_random_number() % 2 == 0 { 2 } else { 99 },  // Continue binary search
        8 => if generate_random_number() % 2 == 0 { 4 } else { 97 },  // Continue binary search
        9 => if generate_random_number() % 2 == 0 { 5 } else { 95 },  // Continue binary search
        _ => generate_random_number() % 100 + 1, // Random guess
    }
}

#[no_mangle]
#[link_section = ".start"]
pub extern "C" fn _start() {
    main();
    loop {}
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
