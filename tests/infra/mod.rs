use std::process::Command;

/// Compile a .snek file to assembly, assemble, link, and run it.
/// Returns Ok(stdout) on success or Err(stderr) if the compiler rejects the program.
fn compile_and_run(name: &str) -> Result<String, String> {
    let snek = format!("tests/{name}.snek");
    let asm = format!("tests/{name}.s");
    let run = format!("tests/{name}.run");

    // Step 1: Compile .snek → .s
    let output = Command::new("cargo")
        .args(["run", "--", &snek, &asm])
        .output()
        .expect("Failed to execute compiler");

    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).to_string());
    }

    // Step 2: Assemble .s → .o  (into runtime/ so the Makefile-style link works)
    let output = Command::new("nasm")
        .args(["-f", "elf64", &asm, "-o", "runtime/our_code.o"])
        .output()
        .expect("Failed to execute nasm");
    if !output.status.success() {
        return Err(format!(
            "nasm failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    // Step 3: Create static library  runtime/libour_code.a
    let output = Command::new("ar")
        .args(["rcs", "runtime/libour_code.a", "runtime/our_code.o"])
        .output()
        .expect("Failed to execute ar");
    if !output.status.success() {
        return Err(format!(
            "ar failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    // Step 4: Link with runtime
    let output = Command::new("rustc")
        .args(["-L", "runtime/", "runtime/start.rs", "-o", &run])
        .output()
        .expect("Failed to execute rustc");
    if !output.status.success() {
        return Err(format!(
            "rustc linking failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    // Step 5: Run
    let output = Command::new(&format!("./{run}"))
        .output()
        .expect("Failed to run program");
    if !output.status.success() {
        return Err(format!(
            "program failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn run_success_test(name: &str, expected: &str) {
    match compile_and_run(name) {
        Ok(output) => assert_eq!(output, expected, "Test '{name}' output mismatch"),
        Err(err) => panic!("Test '{name}' failed:\n{err}"),
    }
}

pub fn run_failure_test(name: &str, expected_err: &str) {
    let snek = format!("tests/{name}.snek");
    let asm = format!("tests/{name}.s");

    let output = Command::new("cargo")
        .args(["run", "--", &snek, &asm])
        .output()
        .expect("Failed to execute compiler");

    assert!(
        !output.status.success(),
        "Test '{name}' should have failed but the compiler succeeded"
    );

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(expected_err),
        "Test '{name}': expected error containing '{expected_err}', got:\n{stderr}"
    );
}
