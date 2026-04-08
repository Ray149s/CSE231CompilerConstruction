test/%.s: test/%.snek src/main.rs
	cargo run -- $< $@

test/%.run: test/%.s runtime/start.rs
	nasm -f elf64 $< -o runtime/our_code.o
	ar rcs runtime/libour_code.a runtime/our_code.o
	rustc -L runtime/ runtime/start.rs -o $@

.PHONY: clean
clean:
	rm -f test/*.s test/*.run runtime/our_code.o runtime/libour_code.a
