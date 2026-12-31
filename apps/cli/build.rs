//! Builds the tool again when a migration is added: `sqlx::migrate!` embeds
//! the folder, but only watches the files it already knows.

fn main() {
    println!("cargo::rerun-if-changed=../../migrations");
}
