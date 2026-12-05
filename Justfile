# Check the crates and the iOS app against spec/cases.json
test: rust-test ios-test

# The crates' tests, including spec/cases.json, and clippy
rust-test:
    cargo test && cargo clippy --all-targets

# The library and the command alone, without GTK
cli-test:
    cargo test -p heplio && cargo clippy -p heplio --all-targets

# The iOS app's core, run against spec/cases.json on Linux
ios-test:
    swiftc -parse-as-library ios/HeplioApp.swiftpm/Sources/Core.swift -o /tmp/heplio-ios-test && /tmp/heplio-ios-test
    swiftc -parse-as-library -typecheck ios/HeplioApp.swiftpm/Sources/Core.swift ios/HeplioApp.swiftpm/Sources/Fetch.swift

# Run the GNOME app
gtk-run:
    cargo run -p heplio-gtk

# Install the command and the GNOME app, with its icon, desktop entry, and settings schema
gtk-install prefix="~/.local":
    if [ -d gtk/build ]; then meson configure gtk/build --prefix {{prefix}}; else meson setup gtk/build gtk --prefix {{prefix}}; fi
    meson install -C gtk/build
