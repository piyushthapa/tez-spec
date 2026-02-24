use std::io::{self, Write};
use std::process::Command;

use clap::{Parser, Subcommand};
use nepse_api::broker::get_broker;
use nepse_api::session::{Session, SessionStore};
use nepse_api::tms::TmsClient;
use nepse_api::NepseClient;

#[derive(Parser)]
#[command(name = "nepse-cli")]
#[command(about = "CLI tool for querying NEPSE market data")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Fetch the market summary
    MarketSummary,

    /// Log in to a broker's TMS
    Login {
        /// Broker identifier, e.g. "tms26"
        broker: String,
    },

    /// Log out from a broker's TMS (clear stored session)
    Logout {
        /// Broker identifier, e.g. "tms26"
        broker: String,
    },

    /// Show stored session status for a broker
    Status {
        /// Broker identifier, e.g. "tms26"
        broker: String,
    },

    /// Get DP Holding (free balance) for the current user
    DpHolding {
        /// Broker identifier, e.g. "tms26"
        broker: String,
    },
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::MarketSummary => {
            let client = NepseClient::new();
            match client.get_market_summary().await {
                Ok(summary) => println!("{:#?}", summary),
                Err(e) => eprintln!("Error: {e}"),
            }
        }
        Commands::Login { broker: broker_id } => {
            if let Err(e) = handle_login(&broker_id).await {
                eprintln!("Login failed: {e}");
                std::process::exit(1);
            }
        }
        Commands::Logout { broker: broker_id } => {
            if let Err(e) = handle_logout(&broker_id) {
                eprintln!("Logout failed: {e}");
                std::process::exit(1);
            }
        }
        Commands::Status { broker: broker_id } => {
            if let Err(e) = handle_status(&broker_id) {
                eprintln!("Status check failed: {e}");
                std::process::exit(1);
            }
        }
        Commands::DpHolding { broker: broker_id } => {
            if let Err(e) = handle_dp_holding(&broker_id).await {
                eprintln!("Failed to fetch DP holding: {e}");
                std::process::exit(1);
            }
        }
    }
}

async fn handle_login(broker_id: &str) -> Result<(), Box<dyn std::error::Error>> {
    // 1. Look up the broker
    let broker = get_broker(broker_id).ok_or_else(|| {
        format!(
            "Unknown broker '{}'. Use an identifier like 'tms26'.",
            broker_id
        )
    })?;

    println!("Broker: {} (tms{})", broker.name, broker.number);
    println!();

    // 2. Check for existing session
    let store = SessionStore::open_default()?;
    if let Some(session) = store.load_session(&broker_id.to_lowercase())? {
        println!("Existing session found:");
        println!("  Username:   {}", session.username);
        println!("  Logged in:  {}", session.created_at);
        println!();
        print!("Use existing session? [Y/n]: ");
        io::stdout().flush()?;
        let mut answer = String::new();
        io::stdin().read_line(&mut answer)?;
        let answer = answer.trim().to_lowercase();
        if answer.is_empty() || answer == "y" || answer == "yes" {
            println!("Using stored session.");
            return Ok(());
        }
        println!("Starting fresh login...\n");
    }

    // 3. Create TMS client
    let tms = TmsClient::new(broker.clone());

    // 4. Fetch dynamic captcha ID
    print!("Fetching captcha...");
    io::stdout().flush()?;

    let captcha_id = tms.fetch_captcha_id().await?;

    // 5. Fetch captcha image using the dynamic ID
    let captcha_bytes = tms.fetch_captcha_image(&captcha_id).await?;
    println!(" done!\n");

    // 6. Display captcha
    display_captcha(&captcha_bytes)?;
    println!();

    // 7. Prompt for credentials
    print!("Username: ");
    io::stdout().flush()?;
    let mut username = String::new();
    io::stdin().read_line(&mut username)?;
    let username = username.trim();

    let password = rpassword::prompt_password("Password: ")?;

    print!("Captcha: ");
    io::stdout().flush()?;
    let mut captcha = String::new();
    io::stdin().read_line(&mut captcha)?;
    let captcha = captcha.trim();

    // 8. Attempt login with the dynamic captcha ID
    println!("\nLogging in...");
    let response = tms.login(username, &password, captcha, &captcha_id).await?;

    // 9. Save session
    let session = Session {
        broker_id: broker_id.to_lowercase(),
        username: username.to_string(),
        rid: response.cookies.rid,
        aid: response.cookies.aid,
        xsrf_token: response.cookies.xsrf_token,
        user_id: response.user_id,
        tms_session_id: response.tms_session_id,
        created_at: chrono::Utc::now().to_rfc3339(),
    };
    store.save_session(&session)?;

    // Save client if details were returned
    if let (Some(code), Some(id)) = (response.client_member_code, response.client_id) {
        let client = nepse_api::session::Client {
            broker_id: broker_id.to_lowercase(),
            client_member_code: code,
            client_id: id,
        };
        store.save_client(&client)?;
    }

    println!("Login successful! Session saved.");
    println!(
        "Response: {}",
        serde_json::to_string_pretty(&response.body)?
    );

    Ok(())
}

fn handle_logout(broker_id: &str) -> Result<(), Box<dyn std::error::Error>> {
    let broker = get_broker(broker_id).ok_or_else(|| {
        format!("Unknown broker '{}'.", broker_id)
    })?;

    let store = SessionStore::open_default()?;
    store.clear_session(&broker_id.to_lowercase())?;

    println!(
        "Logged out from {} (tms{}).",
        broker.name, broker.number
    );
    Ok(())
}

fn handle_status(broker_id: &str) -> Result<(), Box<dyn std::error::Error>> {
    let broker = get_broker(broker_id).ok_or_else(|| {
        format!("Unknown broker '{}'.", broker_id)
    })?;

    let store = SessionStore::open_default()?;
    match store.load_session(&broker_id.to_lowercase())? {
        Some(session) => {
            println!("Session for {} (tms{}):", broker.name, broker.number);
            println!("  Username:    {}", session.username);
            
            // Look up client mapping
            if let Ok(Some(client)) = store.load_client(&broker_id.to_lowercase(), &session.username) {
                println!("  Client ID:   {}", client.client_id);
            }

            println!(
                "  XSRF-Token:  {}...",
                &session.xsrf_token[..8.min(session.xsrf_token.len())]
            );
            println!("  Logged in:   {}", session.created_at);
        }
        None => {
            println!(
                "No active session for {} (tms{}).",
                broker.name, broker.number
            );
        }
    }
    Ok(())
}

async fn handle_dp_holding(broker_id: &str) -> Result<(), Box<dyn std::error::Error>> {
    let broker = get_broker(broker_id).ok_or_else(|| {
        format!("Unknown broker '{}'.", broker_id)
    })?;

    let store = SessionStore::open_default()?;
    let session = store.load_session(&broker_id.to_lowercase())?.ok_or_else(|| {
        "No active session found. Please login first."
    })?;

    // Look up client mapping
    let client = store
        .load_client(&broker_id.to_lowercase(), &session.username)?
        .ok_or_else(|| {
            "No client mapping found for this user. Please log in again to save client details."
        })?;

    let tms = TmsClient::new(broker.clone());
    println!("Fetching DP Holding for {} (tms{})...", session.username, broker.number);

    let holding = tms.get_dp_holding(&session, client.client_id).await?;
    println!("{}", serde_json::to_string_pretty(&holding)?);

    Ok(())
}

fn display_captcha(image_bytes: &[u8]) -> Result<(), Box<dyn std::error::Error>> {
    // Save to temp file as fallback
    let tmp = tempfile::Builder::new().suffix(".png").tempfile()?;
    std::fs::write(tmp.path(), image_bytes)?;

    // Try to render in terminal via viuer
    match image::load_from_memory(image_bytes) {
        Ok(img) => {
            let conf = viuer::Config {
                width: Some(80),
                height: Some(15),
                absolute_offset: false,
                ..Default::default()
            };
            let _ = viuer::print(&img, &conf);
        }
        Err(_) => {
            eprintln!("Could not render captcha in terminal.");
        }
    }

    // Also open with system viewer
    println!(
        "  Captcha image: {}",
        tmp.path().display()
    );
    let _ = Command::new("xdg-open")
        .arg(tmp.path())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();

    // Keep temp file alive
    let _ = tmp.into_temp_path();

    Ok(())
}
