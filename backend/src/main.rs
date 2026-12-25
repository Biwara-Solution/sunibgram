use std::process::ExitCode;

#[tokio::main]
async fn main() -> ExitCode {
    let settings = dotenvy::dotenv();
    tracing_subscriber::fmt()
        // What `export` prints is a file, without lines of the log in it.
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into()),
        )
        .init();
    // Without the file the settings come from the environment, as in Docker.
    if let Err(error) = settings.as_ref()
        && !error.not_found()
    {
        tracing::error!("{}", unreadable(error));
        return ExitCode::FAILURE;
    }
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let done = match arguments.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [] => sunibgram::app::serve::run().await,
        ["export", email] => sunibgram::app::serve::export(email).await.map(|copy| println!("{copy}")),
        _ => Err("use it without words to start, or with: export <email>".into()),
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            tracing::error!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Never the line itself: it can hold a password.
fn unreadable(error: &dotenvy::Error) -> String {
    match error {
        dotenvy::Error::LineParse(_, _) => {
            ".env has a line that is not NAME=value. Put a value with spaces in quotes".into()
        }
        other => format!(".env: {other}"),
    }
}
