// 002 - Personal Greeting 
// A fairly simple project that requests the user for input(their name), and then returns the text: "Hello (user)! Welcome to Rust"

use std::io; // imports the input/output functions from the standard library
use std::io::Write; // uses the Write trait

fn main() -> io::Result<()> {

    let mut name = String::new();

    print!("What is your name? ");

    io::stdout().flush()?;

    io::stdin().read_line (&mut name)?;

    let name = name.trim();

    println!("Hello, {}! Welcome to Rust.", name);



    return Ok(());



}

// I won't lie, this was pretty hard for me the first time I tried to code it. I had to search the Rust Documentation for definitions and other things related to the Standard library. I'd give this a 3/10 in difficulty 