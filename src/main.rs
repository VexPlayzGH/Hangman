fn replace_nth_char(s: &str, idx: usize, newchar: char) -> String {
    s.chars()
        .enumerate()
        .map(|(i, c)| if i == idx { newchar } else { c })
        .collect()
}

macro_rules! readln {
    ($s:ident) => {
        std::io::stdin().read_line(&mut $s).unwrap();
    };
}

fn clear_screen() {
    use std::io::Write;

    #[cfg(windows)]
    {
        let _ = std::io::stdout().flush();
        let _ = std::process::Command::new("cmd")
            .args(["/C", "cls"])
            .status();
    }

    #[cfg(not(windows))]
    {
        print!("\x1B[2J\x1B[3J\x1B[1;1H");
        let _ = std::io::stdout().flush();
    }
}

fn main() {
    let mut word: String = String::new();
    println!("Enter the desired word");
    readln!(word);
    word = word.to_ascii_uppercase();
    let mut invalid: Vec<char> = Vec::new();
    let mut lives: u8 = 7;
    let mut row: String = String::new();
    for i in 1..=word.trim().len() {
        match word.trim().chars().nth(i - 1) {
            Some('/') | Some(' ') | Some('[') | Some(']') | Some('{') | Some('}') | Some('.')
            | Some(',') | Some('?') | Some('!') | Some('#') => {
                row.push(word.trim().chars().nth(i - 1).unwrap())
            }
            _ => row.push('_'),
        }
    }
    clear_screen();
    println!("\n{}\t\tLives: {}", &row, lives);
    println!("\n\nMake your guess! (A-Z, 0-9)");
    let mut letter: String = String::new();
    while lives > 0 {
        letter.clear();
        readln!(letter);
        let mut lett: char = letter.trim().chars().nth(0).unwrap();
        match lett {
            '/' | '[' | ']' | '{' | '}' | '.' | ',' | '?' | '!' | '#' => {}
            _ => lett = lett.to_ascii_uppercase(),
        }
        if word.contains(lett) {
            for l in 0..word.trim().len() {
                if Some(lett) == word.chars().nth(l) {
                    row = replace_nth_char(row.as_str(), l, lett);
                }
            }
        } else {
            if !invalid.contains(&lett) {
                invalid.push(lett);
                lives -= 1;
                if lives == 0 {
                    println!("\nYou lost!");
                }
            } else {
                println!("You have already tried that one...");
            }
        }
        if lives > 0 {
            clear_screen();
            println!("\n{}\t\tLives: {}\t\tInvalid: {:?}", &row, lives, invalid);
            println!("\n\nMake your guess! (A-Z, 0-9)");
        } else {
            println!("The word was {}", word);
        }
        if !row.contains('_') {
            println!("\nYou win!");
            break;
        }
    }
    println!("\n\nPress any key to quit . . .");
    let mut exit: String = String::new();
    readln!(exit);
}
