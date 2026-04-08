use im::HashMap;
use sexp::Atom::*;
use sexp::*;
use std::env;
use std::fs;

// ---------------------------------------------------------------------------
// Abstract Syntax
// ---------------------------------------------------------------------------

#[derive(Debug)]
enum Op1 {
    Add1,
    Sub1,
}

#[derive(Debug)]
enum Op2 {
    Plus,
    Minus,
    Times,
}

#[derive(Debug)]
enum Expr {
    Number(i32),
    Id(String),
    Let(Vec<(String, Expr)>, Box<Expr>),
    UnOp(Op1, Box<Expr>),
    BinOp(Op2, Box<Expr>, Box<Expr>),
}

// ---------------------------------------------------------------------------
// Assembly Representation
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
enum Reg {
    RAX,
    RSP,
}

#[derive(Debug, Clone)]
enum Val {
    Reg(Reg),
    Imm(i64),
    RegOffset(Reg, i32), // [reg - offset]
}

#[derive(Debug)]
enum Instr {
    IMov(Val, Val),
    IAdd(Val, Val),
    ISub(Val, Val),
    IMul(Val, Val),
}

// ---------------------------------------------------------------------------
// Parser
// ---------------------------------------------------------------------------

fn is_reserved(s: &str) -> bool {
    matches!(s, "let" | "add1" | "sub1")
}

fn parse_expr(s: &Sexp) -> Expr {
    match s {
        Sexp::Atom(I(n)) => {
            if *n > i32::MAX as i64 || *n < i32::MIN as i64 {
                panic!("Invalid: number literal out of i32 range: {n}");
            }
            Expr::Number(*n as i32)
        }
        Sexp::Atom(S(name)) => {
            if is_reserved(name) {
                panic!("Invalid: keyword used as identifier: {name}");
            }
            Expr::Id(name.clone())
        }
        Sexp::Atom(F(_)) => panic!("Invalid: floating point not supported"),
        Sexp::List(vec) => {
            if vec.is_empty() {
                panic!("Invalid: empty expression");
            }
            match &vec[0] {
                Sexp::Atom(S(op)) if op == "add1" => {
                    if vec.len() != 2 {
                        panic!("Invalid: add1 takes exactly one argument");
                    }
                    Expr::UnOp(Op1::Add1, Box::new(parse_expr(&vec[1])))
                }
                Sexp::Atom(S(op)) if op == "sub1" => {
                    if vec.len() != 2 {
                        panic!("Invalid: sub1 takes exactly one argument");
                    }
                    Expr::UnOp(Op1::Sub1, Box::new(parse_expr(&vec[1])))
                }
                Sexp::Atom(S(op)) if op == "+" => {
                    if vec.len() != 3 {
                        panic!("Invalid: + takes exactly two arguments");
                    }
                    Expr::BinOp(
                        Op2::Plus,
                        Box::new(parse_expr(&vec[1])),
                        Box::new(parse_expr(&vec[2])),
                    )
                }
                Sexp::Atom(S(op)) if op == "-" => {
                    if vec.len() != 3 {
                        panic!("Invalid: - takes exactly two arguments");
                    }
                    Expr::BinOp(
                        Op2::Minus,
                        Box::new(parse_expr(&vec[1])),
                        Box::new(parse_expr(&vec[2])),
                    )
                }
                Sexp::Atom(S(op)) if op == "*" => {
                    if vec.len() != 3 {
                        panic!("Invalid: * takes exactly two arguments");
                    }
                    Expr::BinOp(
                        Op2::Times,
                        Box::new(parse_expr(&vec[1])),
                        Box::new(parse_expr(&vec[2])),
                    )
                }
                Sexp::Atom(S(op)) if op == "let" => {
                    if vec.len() != 3 {
                        panic!("Invalid: let requires bindings and a body");
                    }
                    let bindings = parse_bindings(&vec[1]);
                    let body = parse_expr(&vec[2]);
                    Expr::Let(bindings, Box::new(body))
                }
                _ => panic!("Invalid: unrecognized expression"),
            }
        }
    }
}

fn parse_bindings(s: &Sexp) -> Vec<(String, Expr)> {
    match s {
        Sexp::List(bindings) => {
            if bindings.is_empty() {
                panic!("Invalid: let must have at least one binding");
            }
            bindings.iter().map(parse_bind).collect()
        }
        _ => panic!("Invalid: bindings must be a list"),
    }
}

fn parse_bind(s: &Sexp) -> (String, Expr) {
    match s {
        Sexp::List(vec) => {
            if vec.len() != 2 {
                panic!("Invalid: binding must be (name expr)");
            }
            match &vec[0] {
                Sexp::Atom(S(name)) => {
                    if is_reserved(name) {
                        panic!("Invalid: keyword used as binding name: {name}");
                    }
                    (name.clone(), parse_expr(&vec[1]))
                }
                _ => panic!("Invalid: binding name must be an identifier"),
            }
        }
        _ => panic!("Invalid: each binding must be a list"),
    }
}

// ---------------------------------------------------------------------------
// Compiler  (Expr -> Vec<Instr>)
// ---------------------------------------------------------------------------

/// si  = next available stack index (1-based; slot i lives at [rsp - 8*i])
/// env = maps variable names to their byte-offset from RSP
fn compile_to_instrs(e: &Expr, si: i32, env: &HashMap<String, i32>) -> Vec<Instr> {
    match e {
        Expr::Number(n) => {
            vec![Instr::IMov(Val::Reg(Reg::RAX), Val::Imm(*n as i64))]
        }

        Expr::Id(name) => match env.get(name) {
            Some(&offset) => {
                vec![Instr::IMov(
                    Val::Reg(Reg::RAX),
                    Val::RegOffset(Reg::RSP, offset),
                )]
            }
            None => panic!("Unbound variable identifier {name}"),
        },

        Expr::UnOp(op, expr) => {
            let mut instrs = compile_to_instrs(expr, si, env);
            match op {
                Op1::Add1 => instrs.push(Instr::IAdd(Val::Reg(Reg::RAX), Val::Imm(1))),
                Op1::Sub1 => instrs.push(Instr::ISub(Val::Reg(Reg::RAX), Val::Imm(1))),
            }
            instrs
        }

        Expr::BinOp(op, e1, e2) => {
            // 1. Evaluate e1, save result on the stack at slot `si`
            // 2. Evaluate e2, result lands in RAX
            // 3. Perform the operation between the saved e1 and RAX (e2)
            let stack_offset = si * 8;

            let mut instrs = compile_to_instrs(e1, si + 1, env);
            instrs.push(Instr::IMov(
                Val::RegOffset(Reg::RSP, stack_offset),
                Val::Reg(Reg::RAX),
            ));

            let mut e2_instrs = compile_to_instrs(e2, si + 1, env);
            instrs.append(&mut e2_instrs);

            // Now: [rsp - stack_offset] = e1,  RAX = e2
            match op {
                Op2::Plus => {
                    // rax = e2 + e1 = e1 + e2
                    instrs.push(Instr::IAdd(
                        Val::Reg(Reg::RAX),
                        Val::RegOffset(Reg::RSP, stack_offset),
                    ));
                }
                Op2::Minus => {
                    // We want e1 - e2.  [rsp-off] has e1, rax has e2.
                    // sub [rsp-off], rax  =>  [rsp-off] = e1 - e2
                    // mov rax, [rsp-off]
                    instrs.push(Instr::ISub(
                        Val::RegOffset(Reg::RSP, stack_offset),
                        Val::Reg(Reg::RAX),
                    ));
                    instrs.push(Instr::IMov(
                        Val::Reg(Reg::RAX),
                        Val::RegOffset(Reg::RSP, stack_offset),
                    ));
                }
                Op2::Times => {
                    // imul rax, [rsp-off]  =>  rax = e2 * e1 = e1 * e2
                    instrs.push(Instr::IMul(
                        Val::Reg(Reg::RAX),
                        Val::RegOffset(Reg::RSP, stack_offset),
                    ));
                }
            }
            instrs
        }

        Expr::Let(bindings, body) => {
            // Check for duplicate binding names
            let mut seen = std::collections::HashSet::new();
            for (name, _) in bindings {
                if !seen.insert(name.clone()) {
                    panic!("Duplicate binding");
                }
            }

            let mut instrs = Vec::new();
            let mut cur_env = env.clone();
            let mut cur_si = si;

            for (name, expr) in bindings {
                // Compile the binding expression (slots from cur_si+1 onward are free)
                let mut bind_instrs = compile_to_instrs(expr, cur_si + 1, &cur_env);
                instrs.append(&mut bind_instrs);

                // Store result at slot cur_si
                let stack_offset = cur_si * 8;
                instrs.push(Instr::IMov(
                    Val::RegOffset(Reg::RSP, stack_offset),
                    Val::Reg(Reg::RAX),
                ));

                cur_env = cur_env.update(name.clone(), stack_offset);
                cur_si += 1;
            }

            // Compile the body
            let mut body_instrs = compile_to_instrs(body, cur_si, &cur_env);
            instrs.append(&mut body_instrs);
            instrs
        }
    }
}

// ---------------------------------------------------------------------------
// Code Generation  (Instr/Val -> String)
// ---------------------------------------------------------------------------

fn val_to_str(v: &Val) -> String {
    match v {
        Val::Reg(Reg::RAX) => "rax".to_string(),
        Val::Reg(Reg::RSP) => "rsp".to_string(),
        Val::Imm(n) => n.to_string(),
        Val::RegOffset(reg, offset) => {
            let reg_str = match reg {
                Reg::RAX => "rax",
                Reg::RSP => "rsp",
            };
            format!("[{reg_str} - {offset}]")
        }
    }
}

fn instr_to_str(i: &Instr) -> String {
    match i {
        Instr::IMov(dst, src) => format!("  mov {}, {}", val_to_str(dst), val_to_str(src)),
        Instr::IAdd(dst, src) => format!("  add {}, {}", val_to_str(dst), val_to_str(src)),
        Instr::ISub(dst, src) => format!("  sub {}, {}", val_to_str(dst), val_to_str(src)),
        Instr::IMul(dst, src) => format!("  imul {}, {}", val_to_str(dst), val_to_str(src)),
    }
}

fn compile(e: &Expr) -> String {
    let env = HashMap::new();
    let instrs = compile_to_instrs(e, 2, &env);
    let body: String = instrs.iter().map(instr_to_str).collect::<Vec<_>>().join("\n");
    format!(
        "\
section .text
global our_code_starts_here
our_code_starts_here:
{body}
  ret
"
    )
}

// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

fn main() {
    let args: Vec<String> = env::args().collect();
    let in_name = &args[1];
    let out_name = &args[2];

    let contents = fs::read_to_string(in_name).expect("Failed to read input file");
    let sexp =
        sexp::parse(&contents).unwrap_or_else(|_| panic!("Invalid: malformed s-expression"));
    let expr = parse_expr(&sexp);
    let result = compile(&expr);
    fs::write(out_name, result).expect("Failed to write output file");
}
