use colored::Colorize;
use std::env;

macro_rules! fmt {
    (21) => {
        "{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}"
    };
    (30) => {
        "{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}"
    };
    (27) => {
        "{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}{}"
    };
    (3) => {
        "{}{}{}"
    };
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 && args[1] == "--help" {
        println!("Yamaha PSR-3 Keyboard Display");
        println!("Usage: {} [--help]", args[0]);
        return;
    }

    print_keyboard();
}

fn print_keyboard() {
    let B = "█".black();
    let W = "█".white();
    let Y = "█".yellow();

    println!(
        "   C# D#    F# G# A#    C# D#    F# G# A#    C# D#    F# G# A#    C# D#    F# G# A#   "
    );

    print!(
        fmt!(21),
        W, W, B, B, Y, B, B, W, W, Y, Y, B, B, W, B, B, Y, B, B, W, W
    );
    print!(
        fmt!(21),
        Y, Y, B, B, W, B, B, Y, Y, W, W, B, B, Y, B, B, W, B, B, Y, Y
    );
    print!(
        fmt!(21),
        W, W, B, B, Y, B, B, W, W, Y, Y, B, B, W, B, B, Y, B, B, W, W
    );
    print!(
        fmt!(21),
        Y, Y, B, B, W, B, B, Y, Y, W, W, B, B, Y, B, B, W, B, B, Y, Y
    );
    print!(fmt!(3), W, W, W);
    println!();

    print!(
        fmt!(30),
        W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y
    );
    print!(
        fmt!(30),
        W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y
    );
    print!(
        fmt!(27),
        W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W, Y, Y, Y, W, W, W
    );
    println!();

    println!(
        " C  D  E  F  G  A  B  C  D  E  F  G  A  B  C  D  E  F  G  A  B  C  D  E  F  G  A  B  C "
    );
}
