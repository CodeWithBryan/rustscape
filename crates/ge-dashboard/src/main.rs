//! rs09-ge-dashboard: see docs/ge-dashboard.md.
use rs09_ge_dashboard::{App, ge, history, http, names::Names};
use std::net::TcpListener;
use std::path::PathBuf;
use std::sync::Arc;

const USAGE: &str =
    "rs09-ge-dashboard [--ge-db FILE | --eco-data DIR] [--history FILE] [--interval SECS]
                  [--retention-days N] [--listen IP:PORT] [--item-names FILE.json] [--cache DIR]
                  [--auth USER:PASS] [--once]

Samples the world's Grand Exchange database (read-only) into its own history
file and serves a dashboard over HTTP.

  --ge-db FILE         the GE database (default: <eco-data>/grandexchange.db)
  --eco-data DIR       the world's paths.eco_data directory (default data/eco)
  --history FILE       the dashboard's own history database (default ge-history.db)
  --interval SECS      seconds between samples (default 60)
  --retention-days N   drop samples older than N days, 0 keeps all (default 90)
  --listen IP:PORT     HTTP address (default 127.0.0.1:8090)
  --item-names FILE    JSON item names: {\"id\": \"name\"} or [{\"id\":..,\"name\":..}]
  --cache DIR          read item names from the revision 530 cache
  --auth USER:PASS     require HTTP basic auth (or env RS09_GE_DASHBOARD_AUTH)
  --once               take one sample, print it and exit (no server)";

fn main() {
    if let Err(e) = run() {
        eprintln!("rs09-ge-dashboard: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut ge_db: Option<PathBuf> = None;
    let mut eco = PathBuf::from("data/eco");
    let mut history_path = PathBuf::from("ge-history.db");
    let mut interval = 60u64;
    let mut retention = 90u64;
    let mut listen = "127.0.0.1:8090".to_string();
    let mut names_file: Option<PathBuf> = None;
    let mut cache: Option<PathBuf> = None;
    let mut auth = std::env::var("RS09_GE_DASHBOARD_AUTH")
        .ok()
        .filter(|a| !a.is_empty());
    let mut once = false;
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().ok_or(format!("missing value for {name}"));
        match arg.as_str() {
            "--ge-db" => ge_db = Some(value("--ge-db")?.into()),
            "--eco-data" => eco = value("--eco-data")?.into(),
            "--history" => history_path = value("--history")?.into(),
            "--interval" => {
                interval = value("--interval")?
                    .parse()
                    .map_err(|_| "--interval is not a number")?;
                if interval == 0 {
                    return Err("--interval must be at least 1".into());
                }
            }
            "--retention-days" => {
                retention = value("--retention-days")?
                    .parse()
                    .map_err(|_| "--retention-days is not a number")?
            }
            "--listen" => listen = value("--listen")?,
            "--item-names" => names_file = Some(value("--item-names")?.into()),
            "--cache" => cache = Some(value("--cache")?.into()),
            "--auth" => auth = Some(value("--auth")?),
            "--once" => once = true,
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            other => return Err(format!("unknown argument {other}\n\n{USAGE}")),
        }
    }
    if auth.as_ref().is_some_and(|a| !a.contains(':')) {
        return Err("--auth must be USER:PASS".into());
    }
    let ge_path = ge_db.unwrap_or_else(|| eco.join(ge::FILE_NAME));

    let mut names = Names::default();
    if let Some(dir) = &cache {
        match Names::from_cache(dir) {
            Ok(n) => {
                eprintln!(
                    "ge-dashboard: {} item names from {}",
                    n.len(),
                    dir.display()
                );
                names = n;
            }
            Err(e) => eprintln!("ge-dashboard: no names from the cache: {e}"),
        }
    }
    if let Some(file) = &names_file {
        let n = Names::from_json_file(file)?;
        eprintln!(
            "ge-dashboard: {} item names from {}",
            n.len(),
            file.display()
        );
        names.extend(n);
    }

    let conn =
        history::open(&history_path).map_err(|e| format!("{}: {e}", history_path.display()))?;
    let mut app = App::new(ge_path, conn, names);
    app.interval_secs = interval;
    app.retention_days = retention;
    app.auth = auth;

    if once {
        let r = app.sample(rs09_ge_dashboard::unix_now())?;
        println!(
            "sample {} at {}: {} items changed, {} items traded{}",
            r.sample_id,
            r.ts,
            r.changed_items,
            r.volume.len(),
            if r.baseline { " (baseline)" } else { "" }
        );
        return Ok(());
    }

    let listener = TcpListener::bind(&listen).map_err(|e| format!("{listen}: {e}"))?;
    let addr = listener.local_addr().map_err(|e| e.to_string())?;
    eprintln!(
        "ge-dashboard: http://{addr}/ (GE database {}, history {}, every {interval} s{})",
        app.ge_path.display(),
        history_path.display(),
        if app.auth.is_some() {
            ", basic auth on"
        } else {
            ""
        }
    );
    if app.auth.is_none() && !addr.ip().is_loopback() {
        eprintln!("ge-dashboard: WARNING: listening beyond loopback without --auth");
    }
    let app = Arc::new(app);
    let sampler = app.clone();
    std::thread::spawn(move || sampler.run_sampler());
    http::serve(listener, app);
    Ok(())
}
