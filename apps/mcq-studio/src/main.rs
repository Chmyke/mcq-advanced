//! Starts the Studio in the browser (`--features web`) or in a desktop window (`--features desktop`).

fn main() {
    #[cfg(feature = "desktop")]
    {
        use dioxus::desktop::{Config, LogicalSize, WindowBuilder};
        // Wide enough for the editor and its preview side by side, and still inside a laptop.
        let window = WindowBuilder::new()
            .with_title("MCQ Advanced Studio")
            .with_inner_size(LogicalSize::new(1240.0, 780.0));
        // Files dropped on the window reach the page, which adds them to the paper.
        let config = Config::new()
            .with_window(window)
            .with_menu(None)
            .with_disable_drag_drop_handler(true);
        // On Windows the window takes its icon from the program's resource (build.rs).
        #[cfg(not(windows))]
        let config = match dioxus::desktop::icon_from_memory::<dioxus::desktop::tao::window::Icon>(
            include_bytes!("../../../packaging/icons/mcq-studio-256.png"),
        ) {
            Ok(icon) => config.with_icon(icon),
            Err(_) => config,
        };
        dioxus::LaunchBuilder::desktop()
            .with_cfg(config)
            .launch(mcq_studio::App);
    }
    #[cfg(all(feature = "web", not(feature = "desktop")))]
    dioxus::launch(mcq_studio::App);
    #[cfg(not(any(feature = "web", feature = "desktop")))]
    eprintln!("Build the Studio with `--features web` or `--features desktop`.");
}
