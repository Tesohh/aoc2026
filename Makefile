run:
	cargo run --bin day$(DAY) -- day$(DAY)/.inputs/$(SIZE)

run-release:
	cargo build --release --bin day$(DAY)
	./target/release/day$(DAY) day$(DAY)/.inputs/$(SIZE)

new:
	cargo new day$(DAY) --bin --vcs none
	@printf '%s\n' \
		'aoc.workspace = true' \
		'owo-colors.workspace = true' \
		'itertools.workspace = true' \
		'' \
		'[dev-dependencies]' \
		'divan.workspace = true' \
		'' \
		'[[bench]]' \
		'name = "benchmark"' \
		'harness = false' >> day$(DAY)/Cargo.toml

	@mkdir day$(DAY)/.inputs

	@mkdir day$(DAY)/benches
	@printf 'fn main() {\n\tdivan::main();\n}\n' > day$(DAY)/benches/benchmark.rs

test:
	cargo test --bin day$(DAY)

bench:
	cargo bench --bin day$(DAY)
