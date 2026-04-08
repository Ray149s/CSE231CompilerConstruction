mod infra;

macro_rules! success_tests {
    ($($name:ident : $file:expr => $expected:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                infra::run_success_test($file, $expected);
            }
        )*
    };
}

macro_rules! failure_tests {
    ($($name:ident : $file:expr => $expected:expr),* $(,)?) => {
        $(
            #[test]
            fn $name() {
                infra::run_failure_test($file, $expected);
            }
        )*
    };
}

success_tests! {
    // --- Numbers ---
    num_pos:          "num_pos"          => "5",
    num_zero:         "num_zero"         => "0",
    num_neg:          "num_neg"          => "-5",
    num_large:        "num_large"        => "2147483647",
    num_min:          "num_min"          => "-2147483648",

    // --- Unary operators ---
    add1_basic:       "add1_basic"       => "6",
    sub1_basic:       "sub1_basic"       => "4",
    nested_unary:     "nested_unary"     => "4",
    add1_neg:         "add1_neg"         => "0",
    sub1_zero:        "sub1_zero"        => "-1",

    // --- Binary operators ---
    plus_basic:       "plus_basic"       => "3",
    minus_basic:      "minus_basic"      => "7",
    times_basic:      "times_basic"      => "12",
    plus_neg:         "plus_neg"         => "-3",
    minus_neg:        "minus_neg"        => "-2",
    times_neg:        "times_neg"        => "-6",
    nested_binop:     "nested_binop"     => "17",
    deep_binop:       "deep_binop"       => "6",

    // --- Let expressions ---
    let_simple:       "let_simple"       => "5",
    let_body:         "let_body"         => "6",
    let_multi:        "let_multi"        => "6",
    let_sequential:   "let_sequential"   => "5",
    let_nested:       "let_nested"       => "6",
    let_shadow:       "let_shadow"       => "10",
    let_in_binop:     "let_in_binop"     => "15",
    let_in_binding:   "let_in_binding"   => "6",
    let_three_vars:   "let_three_vars"   => "6",
    let_complex:      "let_complex"      => "150",

    // --- Mixed / complex ---
    expr_in_let_body: "expr_in_let_body" => "11",
    binop_in_let:     "binop_in_let"     => "35",
    let_chain:        "let_chain"        => "10",
    nested_arith:     "nested_arith"     => "30",
}

failure_tests! {
    err_duplicate:    "err_duplicate"    => "Duplicate binding",
    err_unbound:      "err_unbound"      => "Unbound variable identifier y",
    err_unbound_add:  "err_unbound_add"  => "Unbound variable identifier z",
    err_empty:        "err_empty"        => "Invalid",
    err_let_nobody:   "err_let_nobody"   => "Invalid",
    err_bad_op:       "err_bad_op"       => "Invalid",
    err_keyword_id:   "err_keyword_id"   => "Invalid",
    err_let_no_bind:  "err_let_no_bind"  => "Invalid",
}
