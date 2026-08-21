run:
	cargo run

watch:
	watchexec --notify -r -- cargo run

test:
	watchexec --notify -r -- cargo test

test-no-doc:
	watchexec --notify -r -- cargo test --lib

doc:
	cargo doc && python3 -m http.server 1989 --directory target/doc

example:
	watchexec --notify -r -- cargo run --example simple
