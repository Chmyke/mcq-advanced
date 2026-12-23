//! Starts the player in the browser (`--features web`). There is no desktop player: students take
//! papers in a browser, from the website or from the exam room the Studio opens.

fn main() {
    #[cfg(feature = "web")]
    dioxus::launch(mcq_player::App);
    #[cfg(not(feature = "web"))]
    eprintln!("Build the player with tools/build-web.ps1.");
}
