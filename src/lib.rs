use std::{fs, io, path::Path};

use lexer::Lexer;
use parser::Parser;
use walkdir::{DirEntry, WalkDir};

mod ast;
mod bytecode;
mod lexer;
mod parser;

pub fn compile_code(src: &str) -> io::Result<()> {
    let lexer = Lexer::new(&src);
    let tokens = lexer.run();

    println!("<== Printing Tokens ==>");
    for tok in &tokens {
        use lexer::TokenType;

        print!("[line {}; col {}] ", tok.line, tok.column);

        match tok.ty {
            TokenType::Ident => println!("{}: \"{}\"", tok.ty, tok.text),
            TokenType::Int => println!("{}: {}", tok.ty, tok.text),
            TokenType::Float => println!("{}: {}", tok.ty, tok.text),
            TokenType::String => println!("{}: \"{}\"", tok.ty, tok.text),
            _ => println!("{}", tok.ty),
        }
    }
    println!();

    let parser = Parser::new(&tokens);
    let ast = parser.run();

    println!("<== Printing AST ==>");
    println!("{}", ast);
    println!();

    Ok(())
}

pub fn compile_file<P>(path: P) -> io::Result<()>
where
    P: AsRef<Path> + Clone,
{
    let src = std::fs::read_to_string(path.clone())?;

    compile_code(&src)
}

fn is_hidden(entry: &DirEntry) -> bool {
    entry
        .file_name()
        .to_str()
        .map(|s| s.starts_with("."))
        .unwrap_or(false)
}

pub fn tests() -> io::Result<()> {
    // let paths = fs::read_dir("./test")?;
    // let paths = paths.into_iter().flatten().collect::<Vec<fs::DirEntry>>();

    let walker = WalkDir::new("./tests")
        .follow_links(true)
        .into_iter()
        .filter_entry(|e| !is_hidden(e))
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .enumerate();
    for (idx, entry) in walker {
        let path = entry.path();

        println!("<=== Running test {} \"{}\" ===>", idx, path.display());
        compile_file(&path)?;
        println!("<=== Ending Test \"{}\" ===>", path.display());
        println!();
    }

    Ok(())
}
