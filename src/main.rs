use rand::Rng;
use clearscreen;
mod functions;

fn main(){
    let mut random = rand::thread_rng();

    let mut gamestate = true;
    let mut aipoints = 0;
    let mut userpoints = 0;
    while gamestate {
        clearscreen::clear().expect("Something went wrong!");
        let decision = random.gen_range(0..3); //0 = rock | 1 = paper | 2 = scissor
        
        println!("{userpoints} your points");
        println!("{aipoints} enemy points");
        println!("");

        let userinput = functions::input();
        if userinput == "rock" {
            match decision {
                0 => {
                    println!("ai chose rock!");
                    functions::pause();
                }
                1 => {
                    println!("ai chose paper!");
                    aipoints += 1;
                    functions::pause();
                }
                2 => {
                    println!("ai chose scissor!");
                    userpoints += 1;
                    functions::pause();
                }
                _ => {
                    println!("Something went wrong!");
                    functions::pause();
                }
            }
        }
        else if userinput == "paper" {
            match decision {
                0 => {
                    println!("ai chose rock!");
                    userpoints += 1;
                    functions::pause();
                }
                1 => {
                    println!("ai chose paper!");
                    functions::pause();
                }
                2 => {
                    println!("ai chose scissor!");
                    aipoints += 1;
                    functions::pause();
                }
                _ => {
                    println!("Something went wrong!");
                    functions::pause();
                }
            }
        }
        else if userinput == "scissor" {
            match decision {
                0 => {
                    println!("ai chose rock!");
                    aipoints += 1;
                    functions::pause();
                }
                1 => {
                    println!("ai chose paper!");
                    userpoints += 1;
                    functions::pause();
                }
                2 => {
                    println!("ai chose scissor!");
                    functions::pause();
                }
                _ => {
                    println!("Something went wrong!");
                    functions::pause();
                }
            }
        }
        else if userinput == "quit" {
            clearscreen::clear().expect("Something went wrong!");
            println!("{userpoints} your points");
            println!("{aipoints} enemy points");
            println!("");
            gamestate = false;
        }
    }
}