use clap::Parser;
use rand::{rngs::OsRng, seq::SliceRandom};
use arboard::Clipboard;

const LETTERS:&str="abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
const NUMBERS:&str="0123456789";
const SYMBOLS:&str="!@#$%^&*()-_=+[]{}|;:,.<>?";

#[derive(Parser)]
struct Cli{
    #[arg(short,long,default_value_t=20)]
    length:usize,

    #[arg(short='n',long,default_value_t=1)]
    count:usize,

    #[arg(long)]
    no_numbers:bool,

    #[arg(long)]
    no_symbols:bool,

    #[arg(short,long)]
    copy:bool,
}

fn main(){

    let cli=Cli::parse();

    let mut set=LETTERS.to_string();
    if !cli.no_numbers{set+=NUMBERS;}
    if !cli.no_symbols{set+=SYMBOLS;}

    let chars:Vec<char>=set.chars().collect();
    let mut rng=OsRng;

    let passwords:Vec<String>=(0..cli.count)
        .map(|_|(0..cli.length)
        .map(|_|chars.choose(&mut rng).unwrap())
        .collect())
        .collect();

    passwords.iter().enumerate()
        .for_each(|(i,p)|println!("{}{}",if cli.count>1{format!("{}. ",i+1)}else{"".into()},p));

    if cli.copy{
        if let Ok(mut c)=Clipboard::new(){
            let _=c.set_text(passwords[0].clone());
            println!("copied to clipboard");
        }
    }
}