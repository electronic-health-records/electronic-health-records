//! Application wiring: the settings, the command line, the routes and `axa`'s middleware stack.

use axa::{
    AppContext, Environment, Error, Result,
    boot::{BootResult, Lookup, TestApp},
    cli::{Cli, Command},
    config::{Config, Defaults, MB},
    logger,
    routes::AppRoutes,
    server,
};
use axum::Router;

use crate::api;

/// The application.
pub struct App;

/// What differs from `axa`'s defaults. An empty database name says there is none.
fn defaults() -> Defaults {
    Defaults {
        database: "",
        port: 1242,
        body_limit: MB,
        request_timeout_seconds: Some(10),
        // The browser reaches this service only through the frontend's own server.
        cors_origins: Some(&[]),
        ..Defaults::default()
    }
}

/// Refuses an environment held to production rules: the service has no sign-in yet.
///
/// # Errors
///
/// When `environment` is production, or a name `axa` treats as production.
pub fn refuse_production(environment: &Environment) -> Result<()> {
    if environment.is_production_like() {
        return Err(Error::string(
            "this service has no sign-in, so it does not start in production",
        ));
    }
    Ok(())
}

impl App {
    /// Every route in `axa`'s standard stack. The server and the tests both use this one.
    ///
    /// # Errors
    ///
    /// When a setting is wrong.
    pub fn router(ctx: &AppContext) -> Result<Router> {
        AppRoutes::with_default_routes()
            .add_route(api::routes())
            .into_app(ctx.clone())
    }

    /// Run the command line.
    ///
    /// # Errors
    ///
    /// When the environment or a setting is refused, or the command fails.
    pub async fn run(cli: Cli) -> Result<()> {
        let environment = cli.environment();
        if let Some(answered) = axa::cli::answer(&cli, &environment, &defaults()).await {
            return answered;
        }
        let Command::Start { .. } = cli.command else {
            return Err(Error::string(
                "this service has no database and no tasks: use start, check or health",
            ));
        };
        refuse_production(&environment)?;
        let mut config = cli.config(&environment, &defaults())?;
        // axa's first value outside production. It can resolve to `::1` alone, where nothing that calls 127.0.0.1
        // finds the service, so the address is named.
        if config.server.binding == "localhost" {
            config.server.binding = "127.0.0.1".into();
        }
        logger::init(env!("CARGO_CRATE_NAME"), &config.logger);
        let ctx = AppContext::new(environment, (), config);
        server::serve(Self::router(&ctx)?, &ctx.config.server).await
    }

    fn boot(config: Config) -> Result<BootResult> {
        let ctx = AppContext::new(Environment::Test, (), config);
        let router = Self::router(&ctx)?;
        Ok(BootResult {
            app_context: ctx,
            router: Some(router),
        })
    }
}

impl TestApp for App {
    async fn boot_test() -> Result<BootResult> {
        Self::boot(Config::from_env(&Environment::Test, &defaults())?)
    }

    async fn boot_test_with(lookup: Lookup) -> Result<BootResult> {
        Self::boot(Config::from_lookup(
            &Environment::Test,
            &defaults(),
            |name| lookup(name),
        )?)
    }
}
