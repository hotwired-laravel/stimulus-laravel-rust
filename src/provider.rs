use laravel::config::app::Environment;
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::install::Install;
use crate::make::Make;
use crate::skills::Skills;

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
    fn register(&self, app: &mut Registrar) {
        if matches!(app.config().app.env, Environment::Local | Environment::Testing) {
            app.commands().add::<Install>().add::<Make>().add::<Skills>();
        }
    }
}
