#[macro_use]
extern crate log;

use {
    anyhow::Result,
    argh,
    crossterm::{
        cursor,
        event::{DisableMouseCapture, EnableMouseCapture},
        terminal::{
            EnterAlternateScreen,
            LeaveAlternateScreen,
        },
        QueueableCommand,
    },
    lapin::{
        app::*,
        campaign,
    },
    log::LevelFilter,
    simplelog,
    std::{
        env,
        io::{
            self,
            BufWriter,
            Write,
        },
        process,
        str::FromStr,
    },
};

/// configure the application log according to env variable.
///
/// There's no log unless the LOG_LEVEL environment variable is set to
///  a valid log level (trace, debug, info, warn, error, off).
/// It goes to stderr:
///      LOG_LEVEL=info lapin 2>lapin.log
fn configure_log() {
    let level = env::var("LOG_LEVEL").unwrap_or_else(|_| "off".to_string());
    if level == "off" {
        return;
    }
    if let Ok(level) = LevelFilter::from_str(&level) {
        simplelog::WriteLogger::init(
            level,
            simplelog::Config::default(),
            io::stderr(),
        )
        .expect("log initialization failed");
        info!(
            "Starting Lapin v{} with log level {}",
            env!("CARGO_PKG_VERSION"),
            level
        );
    }
}

/// execute a "campaign" command, which doesn't need the TUI
fn do_campaign_command(cc: &CampaignCommand) -> Result<()> {
    match &cc.sub {
        CampaignSubCommand::New(ncc) => campaign::create(ncc),
        CampaignSubCommand::Pack(pcc) => campaign::pack(pcc),
    }
}

/// execute all the commands which need the TUI
fn do_tui_command(fromage: Fromage) -> Result<()> {
    let mut w = BufWriter::new(io::stdout());
    w.queue(EnterAlternateScreen)?;
    w.queue(cursor::Hide)?; // hiding the cursor
    w.queue(EnableMouseCapture)?;
    let mut dam = Dam::new()?;
    let mut app = App::new();
    let r = app.run(&mut w, &mut dam, fromage);
    w.queue(DisableMouseCapture)?;
    w.queue(cursor::Show)?;
    w.queue(LeaveAlternateScreen)?;
    w.flush()?;
    r
}

fn main() {
    configure_log();
    let fromage: Fromage = argh::from_env();
    debug!("fromage: {:?}", &fromage);
    let r = match &fromage.command {
        Some(Command::Campaign(cc)) => do_campaign_command(cc),
        _ => do_tui_command(fromage),
    };
    if let Err(e) = r {
        warn!("Error: {:?}", e);
        eprintln!("Error: {:?}", e);
        process::exit(1);
    }
}
