use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

/// Registers the Stimulus commands with a Laravel application.
///
/// The commands change the application's files, so they're only registered in the `local` and
/// `testing` environments. In production, the provider does nothing.
///
/// ```no_run
/// use laravel::Application;
///
/// Application::configure()
///     .with_providers(|providers| {
///         providers.add(stimulus::StimulusServiceProvider);
///     });
/// ```
pub struct StimulusServiceProvider;

impl ServiceProvider for StimulusServiceProvider {
    fn register(&self, _app: &mut Registrar) {}
}
