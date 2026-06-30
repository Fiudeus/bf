mod ast;
mod error;
mod interpreter;
mod optimizer;
mod parser;
mod reader;
use clap::Parser;
use std::process;

#[derive(Debug, Parser)]
#[command(version, about, long_about = None)]
struct Args {
    code_file: String,
    #[arg(short = 'O', long)]
    optimize: bool,
}
fn main() {
    let args = Args::parse();

    let file_body = match reader::read_file(args.code_file.as_str()) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Compilation error: {}", e);
            process::exit(1);
        }
    };

    let raw_ast = match parser::parse(file_body) {
        Ok(ast) => ast,
        Err(e) => {
            eprintln!("Compilation error: {}", e);
            process::exit(1);
        }
    };

    let opt_ast = if args.optimize {
        optimizer::optimize(raw_ast)
    } else {
        raw_ast
    };

    let mut runtime = interpreter::Runtime::new();
    if let Err(e) = runtime.run(&opt_ast) {
        eprintln!("Runtime error: {}", e);
        process::exit(1);
    }

    if let Err(e) = runtime.flush_output() {
        eprintln!("Output error: {}", e);
        process::exit(1);
    }
}
