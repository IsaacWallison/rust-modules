use std::io::{self, Write};

pub fn prompt(prompt: &str) -> String {
    print!("{prompt}");
    
    io::stdout().flush().expect("");

    let mut string = String::new();
    
    io::stdin().read_line(&mut string).expect("Not able to read");

    string
}