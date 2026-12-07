# Rust service: run and build (this file replaces the template's `dev` stubs; the name is what apply-variant.sh imports).

# Run the binary (cargo run); arguments go to the program
[group('dev')]
[positional-arguments]
dev-run *args:
    cargo run --locked -p evocaslab-needs --bin needs -- "$@"

# Build what the repo ships (the binary, release profile)
[group('dev')]
dev-build *args:
    cargo build --release --locked --workspace {{ args }}
