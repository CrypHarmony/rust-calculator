// Simple Basic CLI CALCULATOR in Rust programming language

// We import necessary i/O from the standard library
use std::io;

fn main() {
    println!("Welcome to the Rust CLI Calculator!");
    println!("Enter calculations like 2 + 2");
    println!("Supported operations: +, -, *, /");
    println!("Type 'exit' to quit");

    loop {

        // We create a mutable String to store user input

        let mut input = String::new();

        print!("Enter your calculation..");
        // we flush the output to ensure the prompt is displayed before waiting for input
        io::Write::flush(&mut io::stdout()).unwrap();

        // We read the user input to handle any potential errors
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        // We trim the input to remove any leading/trailing whitespace
        let  input = input.trim();

        // We check if the user wants to exit the program
        if input.eq_ignore_ascii_case("Quit"){
            println!("Goodbye!");
            break;
        }

        // We parse and evaluate the result
        match calculate(input) {
            Ok(result) => println!("Result: {}\n", result),
            Err(e) => println!("Error: {}\n", e),
        }
    }
}


// We create a function that parses the input performing calculations
// Return Result type, either ok(f64) for succesful calculations or Err(String) for errors
fn calculate(input: &str) -> Result<f64, String> {
    // We split the input into parts based on whitespace
    let parts:Vec<&str> = input.split_whitespace().collect();

    // We check if the input has exactly 3 parts (number operator number)
    if parts.len() != 3 {
        return Err("Invalid input format. Use: number operator number".to_string());
    }

    // We check for the first number and parse it to f64
    let num1: f64 = parts[0]
        .parse()
        .map_err(|_| format!("Invalid number: {}", parts[0]))?;

    // We check for the operator
    let operator = parts[1];

    // We check for the second number and parse it to f64
    let num2: f64 = parts[2]
        .parse()
        .map_err(|_| format!("Invalid number: {}", parts[2]))?;

    // We perform the operation based on the operator
    match operator {
        "+" => Ok(num1 + num2),
        "-" => Ok(num1 - num2),
        "*" => Ok(num1 * num2),
        "/" => {
            if num2 == 0.0 {
                Err("Cannot divide by zero".to_string())
            } else {
                Ok(num1 / num2)
            }
        }
        _ => Err(format!("Unsupported operator: {}", operator)),
    }
}



// Key Concepts Explained:  //



//1. OWNERSHIP & BORROWING
  // - Each value in Rust has a single owner.
  // - When the owner goes out of scope, the value is dropped.
   // - References allow borrowing values without taking ownership.
   // - Mutable references allow modifying borrowed values.

   // - '&str' is a borrowed string slice (read only reference)
   // - 'String' is an owned, growable string type.
   // - '&mut' allows mutable borrowing.

 //2. RESULT TYPE: 
   //- Result<T, E> represents either success (Ok(T)) or failure (Err(E)).
    // - Used for error handling without exceptions.
// - The '?' operator propagates errors up the call stack.

// 3. ERROR HANDLING:
 // - Rust encourages handling errors explicitly using Result and Option types.
  //- 'map_err()' transforms errors from one type to another.
// - Pattern matching with 'match' allows handling different cases cleanly.
  //- 'expect()' is used to handle unrecoverable errors by panicking with a message.

//4. PATTERN MATCHING:
 //- 'match' checks a value against patterns and executes corresponding code.
 //- must handle all possible cases 
  //- '-' is catch-all pattern

//6. TYPE INFERENCE 
//- rust infers types when possible 
//- can explicitly annotate: 'let num: f64'

//7. VECTORS
// - 'Vec<T>' is a growable array type.
// - 'collect()' gathers iterator items into a collection like Vec.


// - Variables are immutable by default.
// - Use 'mut' keyword to make a variable mutable.

//8. IMMUTABILITY BY DEFAULT
// - Variables are immutable unless declared with 'mut'.
// - Encourages safer code

// A Rust CLI Clculator is a calculator that runs in the command line interface (CLI) 
// in other words, we make use of it from the terminal.

//We made use of the 'io' module from the standard library to handle user input and output.
// We made use of flush() to ensure the prompt message is displayed before waiting 
// for user input. This is necessary because Rust's standard output is buffered ,meaning 
// it doesn't send text to the terminal right away. They sometimes store it in a waiting 
// area called a buffer and only display it when the buffer is full.

//We made use of trim() to remove any leading or trailing whitespace from the user input.
// Because  when the user types something and presses enter, Rust reads everything
// including the enter key as part of the input.
// n\ is a newline character that repersents  the enter key.
// We used parse() to convert the string input into a floating-point number (f64),
// parse() basically means to analyze a piece of data or text and break it into a structure
// the program can understand.
// Calculate(input): this calls a function named calculate with the variable input
//as an argument.

