//  A CLI tool to manipulate an input String
use std::io::{self, Write};

fn main() {
    println!("--------String Manipulation Tool----------");
    
    loop {
        println!("1) Changing case");
        println!("2) Finding a word");
        println!("3) Reverse the String");
        println!("4) Removing a word");
        println!("5) replacing a word");
        println!("6) Exit");

        let choice: u32 = match get_user_choice("Please select a number :".to_string()) {
            Some(n) => n,
            None => {
                println!("No value");
                6
            }
        };
        let mut string_input: String = string_user_input("Please enter a string to manipulate: ".to_string());

        match choice {
            1 => change_string_case(&mut string_input),
            2 => find_word(&mut string_input),
            3 => reverse_string(&mut string_input),
            4 => remove_word(&mut string_input),
            5 => remplace_word(&mut string_input),
            6 => {
                println!("Goodbye see you next time !");
                return;
            }

            _ => println!("Invalid number, please enter a number from 1 to 6 depending on what you want."),
        };
    }
}

// to get the choice from the user
fn get_user_choice(s: String) -> Option<u32> {
    let mut choice: String = String::new();

    print!("{}", s);
    io::stdout().flush().unwrap();

    io::stdin().read_line(&mut choice).expect("Failed to get your input");

    match choice.trim().parse::<u32>() {
        Ok(n) => Some(n),
        Err(_) => None,
    }
}


fn string_user_input(prompt: String) -> String {
    let mut input: String = String::new();
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).expect("Failed to get your input");
    input.trim().to_string()
}

fn change_string_case(s: &mut String) {
    println!("Please select what you want :");
    println!("1) to uppercase");
    println!("2) to lowercase");
    println!("3) toggle case");
            
    let choice_case = match get_user_choice("Please choose what you want :".to_string()) {
        Some(n) => n,
        None => {
            println!("Please Enter a number !");
            return;
        }
    };
        
    match choice_case {
        1 => { *s = s.to_uppercase(); },
        2 => { *s = s.to_lowercase(); },
        3 => {
            // Toggle based on majority of uppercase/lowercase letters
            let upper_count = s.chars().filter(|c| c.is_uppercase()).count();
            let lower_count = s.chars().filter(|c| c.is_lowercase()).count();
            if upper_count > lower_count {
                *s = s.to_lowercase();
            } else {
                *s = s.to_uppercase();
            }
        }
        _ => {
            println!("Please Enter a valid number as appear on the screen !");
            return;
        }
    }

    // Result
    println!("the result : {}", s);

}


fn find_word(s: &mut String) {
    let keyword: String = string_user_input("Please enter the word you want to find if exists: ".to_string());
    if s.contains(&keyword) {
        println!("Result : the word '{}' exists on the string", keyword);
    } else {
        println!("Result : the word '{}' does not exist on the string", keyword);
        
    }
}

fn reverse_string(s: &mut String) {
    *s = s.chars().rev().collect::<String>();
    println!("the result : {}", s);
}

fn remove_word(s: &mut String) {
    let word_to_remove = string_user_input("please enter the word to remove :".to_string());

    if s.contains(&word_to_remove) {
        let target = word_to_remove.as_str();
        let filtered = s
            .split_whitespace()
            .filter(|w| *w != target)
            .collect::<Vec<&str>>()
            .join(" ");
        *s = filtered;
    } else {
        println!("The word to remove doesn't exist");
    }
}

fn remplace_word(s: &mut String) {
    let old_word = string_user_input("Please enter the word to change : ".to_string());
    let new_word = string_user_input("change with word :".to_string());

    *s = s.replace(&old_word, &new_word);
    println!("the {} is replaced by {}", old_word, new_word);
}
