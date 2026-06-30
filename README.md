# BF – Brainfuck Interpreter

A lightweight, fast, and robust interpreter for the esoteric programming language Brainfuck, written in Rust. It parses source code into an AST, applies optional optimisations, and executes the program with a buffered I/O model.

## Features

- AST-based parsing – builds an abstract syntax tree with support for nested loops.

- Optimisations – optional (-O flag):

- Merges consecutive Add and Move operations.

- Replaces the common pattern [-] with a dedicated Clear instruction.

- Removes no‑op instructions (e.g., Add(0), Move(0)).

- Buffered output – reduces system calls by accumulating output in a buffer and flushing at the end.

- Clear error handling – distinguishes between compilation and runtime errors with user‑friendly messages.

- Command‑line interface – built with clap, supports file argument and optional optimisation flag.

- No external runtime – compiled to a single binary.

## Installation & Build

1. Ensure you have [Rust and Cargo](https://rustup.rs/) installed.

2. Clone or download the source code.

3. - Installation to path

```bash
cargo install --path .
```

- Building

```bash
cargo build --release
```

The executable will be located at target/release/bf.

## Usage

```bash
# Run cli without optimisations

bf <file.bf>

# With optimisations enabled

bf -O <file.bf>

# With using Cargo 
cargo run --release -- <file.bf>
cargo run --release -- -O <file.bf>

# With using bin after cargo build
./target/release/bf <file.bf>
./target/release/bf -O <file.bf>
```

The program expects a single argument: the path to a Brainfuck source file with the extension .bf. It will refuse files with other extensions.

## Example

Given the standard hello_world.bf:

```text
>+++++++++[<++++++++>-]<.>+++++++[<++++>-]<+.+++++++..+++.>>>++++++++[<++++>-]<.>>>++++++++++[<+++++++++>-]<---.<<<<.+++.------.--------.>>+.>++++++++++.
```

Running:

```bash
./target/release/bf hello_world.bf
```

outputs:

```text
Hello World!
```

## Architecture

The project is organised into several independent modules:

|Module| Responsibility|
|---|---|
|ast.rs| Defines the Op enum representing all Brainfuck instructions (Add, Move, Loop, Clear, Input, Output, Skip).|
|parser.rs| Converts source code into an AST; handles nested loops and reports unmatched brackets.|
|optimizer.rs| Applies peephole optimisations to the AST; merges consecutive operations, replaces [-] with Clear, discards no‑ops.|
|interpreter.rs| Executes the AST using a tape of 30 000 cells (Vec<u8>); includes buffered output and bounds checking.|
|error.rs| Defines CompileError and RuntimeError with Display implementations.|
|reader.rs| Reads the file and validates its extension.|
|main.rs| Entry point; parses CLI arguments, orchestrates the pipeline, and flushes output.|

## Performance

The interpreter is designed to be efficient. On a typical system, the hello_world.bf program runs in about 1.3 ms (measured with hyperfine):

```bash
hyperfine 'target/release/bf hello_world.bf'
```

```text
Time (mean ± σ):      1.3 ms ± 0.4 ms    [User: 0.6 ms, System: 1.0 ms]
Range (min … max):    0.0 ms … 2.8 ms    768 runs
```

The core execution (parsing + AST construction + interpretation + flush) takes approximately 73 µs – the rest is process startup overhead.

For larger programs like mandelbrot.bf, the interpreter remains responsive, though execution time naturally scales with the complexity of the input.

## Dependencies

clap – for command‑line argument parsing.

No other external libraries are used.

## Contributing

This is a personal project, but suggestions and improvements are welcome. Feel free to open issues or submit pull requests.

## License

This project is distributed under the MIT License. See the LICENSE file for more information (if you choose to include one).

Author: ReStall71
