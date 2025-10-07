use std::io::{stdin, stdout, Read, Write};

pub fn pause() {
    let mut stdin = stdin(); 
    let mut stdout = stdout();

    write!(stdout, "Press ENTER to continue").unwrap();
    stdout.flush().unwrap();
    let _temp = stdin.read(&mut [0u8]).unwrap();
}

pub fn input() -> String {
    let mut temp = String::new();
    stdin().read_line(&mut temp).expect("Fail!");
    let trim = temp.trim();

    match trim {
        "rock" => return "rock".to_string(),
        "paper" => return "paper".to_string(),
        "scissor" => return "scissor".to_string(),
        "quit" => return "quit".to_string(),
        _ => return ("Someting went wrong reading your input!").to_string(),
    }
}