/*
 * ========================================
 * FloraOS Application: Simple Calculator
 * ========================================
 * Purpose:  A basic calculator with arithmetic operations
 * Developer: AI Assistant
 * License:  MIT License
 * ========================================
 */

#![no_std]
#![no_main]

use core::panic::PanicInfo;
use lib;
use lib::{print, println};

#[derive(Clone, Copy)]
enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Power,
}

struct Calculator {
    memory: f64,
    history: [f64; 10],
    history_index: usize,
}

fn main() {
    println!("========================================");
    println!("         Simple Calculator");
    println!("========================================");
    println!("Supported Operations:");
    println!("+ : Addition");
    println!("- : Subtraction");
    println!("* : Multiplication");
    println!("/ : Division");
    println!("% : Modulo");
    println!("^ : Power");
    println!("========================================");
    
    let mut calc = Calculator {
        memory: 0.0,
        history: [0.0; 10],
        history_index: 0,
    };
    
    // Demonstrate some calculations
    demonstrate_calculations(&mut calc);
    
    println!("\n=== Calculation History ===");
    for (i, result) in calc.history.iter().enumerate() {
        if *result != 0.0 {
            println!("History {}: {}", i + 1, result);
        }
    }
    
    println!("\n=== Memory Value ===");
    println!("Current memory value: {}", calc.memory);
}

fn demonstrate_calculations(calc: &mut Calculator) {
    let test_cases = [
        (10.0, 5.0, Operation::Add, "10 + 5"),
        (20.0, 8.0, Operation::Subtract, "20 - 8"),
        (6.0, 7.0, Operation::Multiply, "6 * 7"),
        (100.0, 4.0, Operation::Divide, "100 / 4"),
        (17.0, 5.0, Operation::Modulo, "17 % 5"),
        (2.0, 8.0, Operation::Power, "2 ^ 8"),
        (3.14, 2.0, Operation::Multiply, "π * 2"),
        (1000.0, 100.0, Operation::Divide, "1000 / 100"),
    ];
    
    for (a, b, op, description) in test_cases.iter() {
        let result = perform_operation(*a, *b, *op);
        println!("{} = {:.2}", description, result);
        
        // Save to history
        save_to_history(calc, result);
        
        // Update memory value
        calc.memory = result;
    }
    
    // Demonstrate some special calculations
    println!("\n=== Special Calculation Demo ===");
    
    // Continuous calculation
    let mut result = 10.0;
    println!("Initial value: {}", result);
    
    result = perform_operation(result, 5.0, Operation::Add);
    println!("+ 5 = {}", result);
    
    result = perform_operation(result, 3.0, Operation::Multiply);
    println!("* 3 = {}", result);
    
    result = perform_operation(result, 2.0, Operation::Divide);
    println!("/ 2 = {}", result);
    
    result = perform_operation(result, 7.0, Operation::Subtract);
    println!("- 7 = {}", result);
    
    println!("Final result: {}", result);
    save_to_history(calc, result);
}

fn perform_operation(a: f64, b: f64, op: Operation) -> f64 {
    match op {
        Operation::Add => a + b,
        Operation::Subtract => a - b,
        Operation::Multiply => a * b,
        Operation::Divide => {
            if b == 0.0 {
                println!("Error: Division by zero!");
                return f64::INFINITY;
            }
            a / b
        },
        Operation::Modulo => {
            if b == 0.0 {
                println!("Error: Modulo operation divisor cannot be zero!");
                return f64::NAN;
            }
            a % b
        },
        Operation::Power => power(a, b),
    }
}

fn power(base: f64, exponent: f64) -> f64 {
    // Simple power implementation for no_std environment
    if exponent == 0.0 {
        return 1.0;
    }
    
    // Handle integer exponents
    let exp_int = exponent as i32;
    if exponent == exp_int as f64 {
        if exp_int > 0 {
            let mut result = 1.0;
            for _ in 0..exp_int {
                result *= base;
            }
            result
        } else {
            let mut result = 1.0;
            for _ in 0..(-exp_int) {
                result /= base;
            }
            result
        }
    } else {
        // For non-integer exponents, use approximation
        // This is a simple approximation - in real systems you'd want better math
        if base > 0.0 {
            // Use log approximation for positive bases
            let log_result = natural_log(base) * exponent;
            natural_exp(log_result)
        } else {
            f64::NAN
        }
    }
}

fn natural_log(x: f64) -> f64 {
    // Simple natural log approximation
    if x <= 0.0 {
        return f64::NAN;
    }
    
    // Use series approximation for small values
    let mut y = (x - 1.0) / (x + 1.0);
    let mut result = 0.0;
    let mut term = y;
    let y_squared = y * y;
    
    for i in 0..10 {
        result += term / (2 * i + 1) as f64;
        term *= y_squared;
    }
    
    2.0 * result
}

fn natural_exp(x: f64) -> f64 {
    // Simple exponential approximation
    let mut result = 1.0;
    let mut term = 1.0;
    
    for i in 1..10 {
        term *= x / i as f64;
        result += term;
    }
    
    result
}

fn save_to_history(calc: &mut Calculator, value: f64) {
    calc.history[calc.history_index] = value;
    calc.history_index = (calc.history_index + 1) % 10;
}

fn factorial(n: u32) -> u64 {
    if n <= 1 {
        1
    } else {
        n as u64 * factorial(n - 1)
    }
}

fn fibonacci(n: u32) -> u64 {
    if n <= 1 {
        n as u64
    } else {
        fibonacci(n - 1) + fibonacci(n - 2)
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
