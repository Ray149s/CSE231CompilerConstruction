use sexp::Atom::*;
use sexp::*;
use std::env;
use std::fs;

enum Expr {
    Num(i32),
    Add1(Box<Expr>),
    Sub1(Box<Expr>),
    Negate(Box<Expr>),
}

fn parse_expr(s: &Sexp) -> Expr {
    match s {
        Sexp::Atom(I(n)) => Expr::Num(i32::try_from(*n).unwrap()),
        Sexp::List(vec) => match &vec[..] {
            [Sexp::Atom(S(op)), e] if op == "add1" => Expr::Add1(Box::new(parse_expr(e))),
            [Sexp::Atom(S(op)), e] if op == "sub1" => Expr::Sub1(Box::new(parse_expr(e))),
            [Sexp::Atom(S(op)), e] if op == "negate" => Expr::Negate(Box::new(parse_expr(e))),
            _ => panic!("parse error"),
        },
        _ => panic!("parse error"),
    }
}

fn eval(e: &Expr) -> i32 {
    match e {
        Expr::Num(n) => *n,
        Expr::Add1(e) => eval(e) + 1,
        Expr::Sub1(e) => eval(e) - 1,
        Expr::Negate(e) => -eval(e),
    }
}

fn compile_expr(e: &Expr) -> String {
    match e {
        Expr::Num(n) => format!("mov rax, {n}"),
        Expr::Add1(e) => compile_expr(e) + "\nadd rax, 1",
        Expr::Sub1(e) => compile_expr(e) + "\nsub rax, 1",
        Expr::Negate(e) => compile_expr(e) + "\nneg rax",
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let in_name = &args[1];
    let out_name = &args[2];

    let contents = fs::read_to_string(in_name).expect("Could not read input file");
    let expr = parse_expr(&parse(&contents).expect("Invalid s-expression"));

    let _ = eval(&expr); // verify the expression evaluates

    let asm = compile_expr(&expr);
    let result = format!(
        "section .text
global our_code_starts_here
our_code_starts_here:
{}
ret
",
        asm
    );

    fs::write(out_name, result).expect("Could not write output file");
}
