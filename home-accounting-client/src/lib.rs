use std::path::Path;

use log::info;
use rusqlite::Connection;

pub mod error;

const ACCOUNT_TABLE_NAME: &str = "accounts";
const TRANSACTIONS_TABLE_NAME: &str = "transactions";
const REOCCURING_TRANSACTIONS_TABLE_NAME: &str = "reoccuring_transactions";

#[derive(Debug)]
pub struct HomeAccountingClient {
    db: Connection,
}

impl HomeAccountingClient {
    /// Create a new [`HomeAccountingClient`].
    ///
    /// `database_path` is the path to the database file.
    pub fn new(database_path: &Path) -> Result<Self, error::Error> {
        let conn = Connection::open(database_path)?;
        info!("Opened database");

        Self::init_db_if_empty(&conn)?;

        Ok(Self { db: conn })
    }

    /// Initializes the db if not initialized.
    ///
    /// Returns if the database was initialized in this function run.
    fn init_db_if_empty(conn: &Connection) -> Result<bool, error::Error> {
        let mut needs_initialization = false;

        let table_names: Vec<&str> = vec![ACCOUNT_TABLE_NAME];
        for table_name in table_names {
            let mut stmt =
                conn.prepare("SELECT name FROM sqlite_master WHERE type='table' AND name=?1;")?;
            let mut rows = stmt.query([table_name])?;

            needs_initialization = rows.next()?.is_none();
        }

        if needs_initialization {
            info!("Initializing database");
            Self::init_db(conn)?;
        }

        Ok(needs_initialization)
    }

    fn init_db(conn: &Connection) -> Result<(), error::Error> {
        conn.execute(
            &format!(
                "CREATE TABLE {} (
            name TEXT NOT NULL UNIQUE,
            description TEXT,
            type STRING NOT NULL,
            starting_balance INTEGER NOT NULL
            );",
                ACCOUNT_TABLE_NAME
            ),
            [],
        )?;

        conn.execute(
            &format!(
                "CREATE TABLE {} (
            account TEXT NOT NULL,
            type TEXT NOT NULL,
            amount INTEGER NOT NULL,
            datetime INTEGER NOT NULL,
            payee TEXT,
            category TEXT,
            notes TEXT,
            reoccuring_transaction INTEGER
            );",
                TRANSACTIONS_TABLE_NAME
            ),
            [],
        )?;

        conn.execute(
            &format!(
                "CREATE TABLE {} (
            account TEXT NOT NULL,
            type TEXT NOT NULL,
            amount INTEGER NOT NULL,
            datetime INTEGER NOT NULL,
            payee TEXT,
            category TEXT,
            notes TEXT,
            reoccurance_intervall TEXT,
            last_execution INTEGER
            );",
                REOCCURING_TRANSACTIONS_TABLE_NAME
            ),
            [],
        )?;

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use std::{fs, path::PathBuf, str::FromStr};

    use crate::HomeAccountingClient;

    const DB_PATH: &str = "./db/home_accounting.sqlite3";

    #[test]
    fn new() {
        init_test();

        let home_accounting_client =
            HomeAccountingClient::new(&PathBuf::from_str(DB_PATH).unwrap()).unwrap();

        cleanup();
    }

    fn init_test() {
        env_logger::init();

        let _ = fs::remove_dir_all("./db");
        fs::create_dir("./db").unwrap();
    }

    fn cleanup() {
        fs::remove_dir_all("./db").unwrap();
    }
}
