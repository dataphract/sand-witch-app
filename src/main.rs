use std::process::exit;

use rusqlite::Connection;

const DB_PATH: &str = "db.sqlite";

fn die_with_usage(arg0: &str) -> ! {
    eprintln!("usage: {arg0} <NAME> <EMAIL>");
    exit(1);
}

fn do_sql(name: &str, email: &str) -> rusqlite::Result<()> {
    let conn = match Connection::open(DB_PATH) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error opening SQLite DB at `{DB_PATH}`: {e}");
            exit(1);
        }
    };

    conn.execute(
        "CREATE TABLE IF NOT EXISTS user (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            email TEXT NOT NULL
        )",
        (),
    )?;

    conn.execute(
        "INSERT INTO user (name, email) VALUES (?1, ?2)",
        (name, email),
    )?;

    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    if args.len() != 3 {
        die_with_usage(&args[0]);
    }

    let name = &args[1];
    let email = &args[2];

    match do_sql(name, email) {
        Ok(()) => (),
        Err(e) => {
            eprintln!("SQLite error: {e}");
            exit(1);
        }
    }
}
