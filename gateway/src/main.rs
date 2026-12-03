use backend::{App, ProviderUrls};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let cfg = match configs::Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Cannot start: {e}");
            std::process::exit(2);
        }
    };
    let pool = database::connect(&cfg.database_url, 20)
        .await
        .expect("cannot connect to the database");
    database::migrate(&pool)
        .await
        .expect("database migration failed");
    let listen = cfg.listen.clone();
    let app = App::new(pool, cfg, ProviderUrls::default()).expect("start");
    // Automatic follow-ups: send every sequence step that is due, once a minute.
    {
        let a = app.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_secs(60)).await;
                if let Err(e) = a.sequences_run_due().await {
                    eprintln!("sequence run failed: {e}");
                }
            }
        });
    }
    let listener = tokio::net::TcpListener::bind(&listen)
        .await
        .expect("cannot listen");
    tracing::info!("ReachAI listening on {listen}");
    gateway::serve(app, listener).await;
}
