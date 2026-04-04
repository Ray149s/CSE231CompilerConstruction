test/%.s: test/%.snek src/main.rs
	cargo run -- $< test/$*.s

test/%.run: test/%.s runtime/start.rs
	nasm -f elf64 test/$*.s -o test/$*.o
	ar rcs test/lib$*.a test/$*.o
	rustc -L test/ -lour_code:$* runtime/start.rs -o test/$*.run
