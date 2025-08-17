/// The `Plugin` trait allows modular extension of the engine by registering systems,
/// resources, and configuration with the [`App`] during startup.
///
/// Plugins are the primary mechanism for adding features to the engine in a reusable,
/// composable way. Each plugin encapsulates its own setup logic and can be added to
/// an [`App`] instance.
///
/// # Example
/// ```
/// use engine_core::plugin::Plugin;
/// use engine_core::app::App;
///
/// struct MyPlugin;
///
/// impl Plugin for MyPlugin {
///     fn build(&self, app: &mut App) {
///         // Register systems, resources, etc.
///     }
/// }
/// ```
pub trait Plugin: std::fmt::Debug {
    /// Registers systems, resources, and configuration with the given [`App`].
    ///
    /// This method is called once when the plugin is added to the app.
    fn build(&self, app: &mut crate::app::Core);
}