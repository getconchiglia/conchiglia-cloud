use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Result, ensure};
use clap::{ArgAction, Parser, Subcommand};
use conchiglia_cloud::accounts::{Accounts, random_code};
use conchiglia_cloud::store::Limits;
use conchiglia_cloud::web::{self, Config};
use conchiglia_cloud::{cheats, covers};

const PORT: u16 = 8766;

/// Shares Nintendo DS saves between Conchiglia and Conchiglia 3DS.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// Folder with the users and their saves
    #[arg(long, env = "CONCHIGLIA_CLOUD_DATA", default_value = "data")]
    data: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run the server
    Serve {
        #[arg(long, env = "CONCHIGLIA_CLOUD_LISTEN", default_value_t = SocketAddr::from(([0, 0, 0, 0], PORT)))]
        listen: SocketAddr,
        /// Games for each user
        #[arg(long, env = "CONCHIGLIA_CLOUD_GAMES", default_value_t = 200, value_parser = at_least_one)]
        games: usize,
        /// Saves kept for each game: the current one and those before it
        #[arg(long, env = "CONCHIGLIA_CLOUD_REVISIONS", default_value_t = 3, value_parser = at_least_one)]
        revisions: usize,
        /// Those who know this code can sign up. Without it, nobody can
        #[arg(long, env = "CONCHIGLIA_CLOUD_INVITE", hide_env_values = true)]
        invite: Option<String>,
        /// Address for computers, if it is not that of the web page
        #[arg(long, env = "CONCHIGLIA_CLOUD_URL")]
        url: Option<String>,
        /// Address for consoles. It has to begin with http://
        #[arg(long, env = "CONCHIGLIA_CLOUD_CONSOLE_URL")]
        console_url: Option<String>,
        /// Show the covers of the games on the web page, downloaded from an online database
        #[arg(long, env = "CONCHIGLIA_CLOUD_COVERS", default_value_t = true, action = ArgAction::Set)]
        covers: bool,
        /// Give devices the cheats of their games, downloaded from an online database
        #[arg(long, env = "CONCHIGLIA_CLOUD_CHEATS", default_value_t = true, action = ArgAction::Set)]
        cheats: bool,
    },
    /// Add a user and print the password. Takes over the saves of a folder without a user
    Add { user: String },
    /// Give a user a new password and print it
    Password { user: String },
    /// Delete a user with all the saves. The server must be stopped
    Remove { user: String },
    /// List the users
    Users,
    /// Check that the server is running here
    Health,
}

fn at_least_one(text: &str) -> Result<usize, String> {
    let number = text.parse().map_err(|_| "not a number".to_owned())?;
    if number == 0 {
        return Err("at least 1".into());
    }
    Ok(number)
}

/// Variables that are left out in `compose.yaml` arrive empty.
fn filled(text: Option<String>) -> Option<String> {
    let text = text?.trim().to_owned();
    (!text.is_empty()).then_some(text)
}

fn main() -> Result<()> {
    let Args { data, command } = Args::parse();
    let accounts = Accounts::new(data.clone());
    match command {
        Command::Serve {
            listen,
            games,
            revisions,
            invite,
            url,
            console_url,
            covers,
            cheats,
        } => {
            let config = Config {
                data,
                limits: Limits { games, revisions },
                invite: filled(invite),
                url: filled(url),
                console_url: filled(console_url),
                covers: covers.then(|| covers::SITE.to_owned()),
                cheats: cheats.then(|| cheats::SITE.to_owned()),
            };
            for url in config.url.iter().chain(&config.console_url) {
                let known = url.starts_with("http://") || url.starts_with("https://");
                ensure!(known, "{url} has to begin with http:// or https://");
            }
            let console = config.console_url.as_deref();
            ensure!(
                !console.is_some_and(|u| u.starts_with("https://")),
                "consoles cannot use https://"
            );
            std::fs::create_dir_all(&config.data)?;
            if config.invite.is_none() {
                println!("nobody can sign up, since CONCHIGLIA_CLOUD_INVITE is not set");
            }
            tokio::runtime::Runtime::new()?.block_on(web::serve(config, listen))?;
        }
        Command::Add { user } => {
            let password = random_code(4)?;
            let added = accounts.add(&user, &password, true)?;
            ensure!(
                added,
                "{user} already exists. `password` makes a new password"
            );
            println!("{password}");
        }
        Command::Password { user } => {
            let password = random_code(4)?;
            accounts.set_password(&user, &password)?;
            println!("{password}");
        }
        Command::Remove { user } => accounts.remove(&user)?,
        Command::Users => accounts.list()?.iter().for_each(|u| println!("{u}")),
        Command::Health => {
            let listen = std::env::var("CONCHIGLIA_CLOUD_LISTEN").ok();
            let port = listen
                .and_then(|l| l.parse().ok())
                .map_or(PORT, |l: SocketAddr| l.port());
            let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))?;
            stream.set_read_timeout(Some(Duration::from_secs(3)))?;
            stream.write_all(b"GET /health HTTP/1.0\r\n\r\n")?;
            let mut answer = String::new();
            stream.read_to_string(&mut answer)?;
            ensure!(answer.starts_with("HTTP/1.0 200"), "it does not work");
        }
    }
    Ok(())
}
