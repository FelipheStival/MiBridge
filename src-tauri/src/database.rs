//! O banco SQLite do app. Quem escreve o SQL é a interface (Drizzle); aqui ele só é executado,
//! numa conexão única, para que um lote seja uma transação de verdade.

use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use rusqlite::limits::Limit;
use rusqlite::types::{Value, ValueRef};
use rusqlite::{params_from_iter, Connection};
use serde::Deserialize;
use serde_json::Value as Json;

#[derive(Deserialize)]
pub struct Statement {
    pub sql: String,
    #[serde(default)]
    pub params: Vec<Json>,
}

/// As linhas de um comando, cada uma com os valores na ordem das colunas. Em lista, e não em
/// objeto: num join duas colunas podem ter o mesmo nome.
pub type Rows = Vec<Vec<Json>>;

pub struct Database(Mutex<Connection>);

fn failed(error: rusqlite::Error) -> String {
    format!("Falha no banco de dados: {error}")
}

/// Texto, número, nulo ou, para binários, uma lista de bytes.
fn bind(value: &Json) -> Result<Value, String> {
    let refused = || format!("Valor que o banco não aceita: {value}");
    Ok(match value {
        Json::Null => Value::Null,
        Json::Bool(flag) => Value::Integer((*flag).into()),
        Json::Number(number) => match number.as_i64() {
            Some(integer) => Value::Integer(integer),
            None => Value::Real(number.as_f64().ok_or_else(refused)?),
        },
        Json::String(text) => Value::Text(text.clone()),
        Json::Array(bytes) => Value::Blob(bytes.iter().map(|b| b.as_u64().and_then(|b| u8::try_from(b).ok()).ok_or_else(refused)).collect::<Result<_, _>>()?),
        Json::Object(_) => return Err(refused()),
    })
}

fn read(value: ValueRef) -> Json {
    match value {
        ValueRef::Null => Json::Null,
        ValueRef::Integer(integer) => integer.into(),
        ValueRef::Real(real) => real.into(),
        ValueRef::Text(text) => String::from_utf8_lossy(text).into_owned().into(),
        ValueRef::Blob(bytes) => bytes.into(),
    }
}

fn run(connection: &Connection, sql: &str, params: &[Json]) -> Result<Rows, String> {
    let values = params.iter().map(bind).collect::<Result<Vec<_>, _>>()?;
    let mut statement = connection.prepare(sql).map_err(failed)?;
    let columns = statement.column_count();
    let mut rows = statement.query(params_from_iter(values)).map_err(failed)?;
    let mut out = Vec::new();
    while let Some(row) = rows.next().map_err(failed)? {
        out.push((0..columns).map(|i| row.get_ref(i).map(read).map_err(failed)).collect::<Result<_, _>>()?);
    }
    Ok(out)
}

const BY_HAND: &str = "BEGIN, COMMIT e ROLLBACK não são aceitos: use um lote.";

impl Database {
    pub fn open(path: &Path) -> Result<Self, String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("Não consegui criar a pasta do banco: {e}"))?;
        }
        let connection = Connection::open(path).map_err(failed)?;
        connection.busy_timeout(Duration::from_secs(5)).map_err(failed)?;
        connection.execute_batch("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON;").map_err(failed)?;
        // sem `ATTACH`, o SQL que vem da interface não alcança outros arquivos
        connection.set_limit(Limit::SQLITE_LIMIT_ATTACHED, 0).map_err(failed)?;
        Ok(Self(Mutex::new(connection)))
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, Connection>, String> {
        self.0.lock().map_err(|e| e.to_string())
    }

    /// Um comando sozinho.
    pub fn query(&self, sql: &str, params: &[Json]) -> Result<Rows, String> {
        let connection = self.lock()?;
        let result = run(&connection, sql, params);
        if !connection.is_autocommit() {
            connection.execute_batch("ROLLBACK").map_err(failed)?;
            return Err(BY_HAND.into());
        }
        result
    }

    /// Todos os comandos, ou nenhum.
    pub fn batch(&self, statements: &[Statement]) -> Result<Vec<Rows>, String> {
        let mut connection = self.lock()?;
        let transaction = connection.transaction().map_err(failed)?;
        let mut out = Vec::new();
        for statement in statements {
            out.push(run(&transaction, &statement.sql, &statement.params)?);
            // um `COMMIT` no meio encerraria a transação e o resto ficaria solto
            if transaction.is_autocommit() {
                return Err(BY_HAND.into());
            }
        }
        transaction.commit().map_err(failed)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;

    struct Temp(PathBuf);
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn open(tag: &str) -> (Temp, Database) {
        let dir = std::env::temp_dir().join(format!("mibridge-db-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let database = Database::open(&dir.join("app.db")).unwrap();
        database.query("CREATE TABLE t (id INTEGER PRIMARY KEY, v)", &[]).unwrap();
        (Temp(dir), database)
    }

    fn statement(sql: &str, params: Vec<Json>) -> Statement {
        Statement { sql: sql.into(), params }
    }

    fn count(database: &Database) -> Json {
        database.query("SELECT count(*) FROM t", &[]).unwrap()[0][0].clone()
    }

    #[test]
    fn a_batch_that_fails_leaves_nothing_behind() {
        let (_dir, database) = open("rollback");
        let result = database.batch(&[
            statement("INSERT INTO t (id, v) VALUES (1, 'a')", vec![]),
            statement("INSERT INTO t (id, v) VALUES (2, 'b')", vec![]),
            // chave repetida
            statement("INSERT INTO t (id, v) VALUES (1, 'c')", vec![]),
        ]);
        assert!(result.is_err());
        assert_eq!(count(&database), json!(0));
    }

    #[test]
    fn a_batch_that_works_is_kept_and_answers_each_statement() {
        let (_dir, database) = open("commit");
        let answers = database
            .batch(&[
                statement("INSERT INTO t (v) VALUES (?1)", vec![json!("a")]),
                statement("SELECT v FROM t", vec![]),
            ])
            .unwrap();
        assert_eq!(answers, vec![vec![], vec![vec![json!("a")]]]);
        assert_eq!(count(&database), json!(1));
    }

    #[test]
    fn values_keep_their_types() {
        let (_dir, database) = open("types");
        let values = [json!(null), json!(true), json!(1_796_156_022u64), json!(1.5), json!("texto"), json!([0, 127, 255])];
        for value in &values {
            database.query("INSERT INTO t (v) VALUES (?1)", std::slice::from_ref(value)).unwrap();
        }
        let rows = database.query("SELECT v, typeof(v) FROM t ORDER BY id", &[]).unwrap();
        let expected = [
            (json!(null), "null"),
            (json!(1), "integer"),
            (json!(1_796_156_022u64), "integer"),
            (json!(1.5), "real"),
            (json!("texto"), "text"),
            (json!([0, 127, 255]), "blob"),
        ];
        assert_eq!(rows, expected.map(|(value, kind)| vec![value, json!(kind)]));
        assert!(database.query("INSERT INTO t (v) VALUES (?1)", &[json!([256])]).is_err());
        assert!(database.query("INSERT INTO t (v) VALUES (?1)", &[json!({"a": 1})]).is_err());
    }

    /// O que o plugin de SQL perde: duas colunas com o mesmo nome num join.
    #[test]
    fn columns_with_the_same_name_do_not_overwrite_each_other() {
        let (_dir, database) = open("join");
        database.query("INSERT INTO t (id, v) VALUES (7, 'a')", &[]).unwrap();
        let rows = database.query("SELECT a.id, b.id + 1 AS id FROM t a, t b", &[]).unwrap();
        assert_eq!(rows, [[json!(7), json!(8)]]);
    }

    #[test]
    fn enforces_foreign_keys_and_uses_wal() {
        let (_dir, database) = open("pragmas");
        database.query("CREATE TABLE child (t_id INTEGER REFERENCES t (id))", &[]).unwrap();
        assert!(database.query("INSERT INTO child VALUES (99)", &[]).is_err());
        assert_eq!(database.query("PRAGMA journal_mode", &[]).unwrap(), [[json!("wal")]]);
    }

    /// Uma transação aberta à mão ficaria presa na conexão, que é a mesma para todos.
    #[test]
    fn refuses_a_transaction_opened_by_hand() {
        let (_dir, database) = open("begin");
        assert!(database.query("BEGIN", &[]).is_err());
        database.batch(&[statement("INSERT INTO t (v) VALUES (1)", vec![])]).unwrap();
        assert!(database.batch(&[statement("COMMIT", vec![])]).is_err());
        assert_eq!(count(&database), json!(1));
    }

    /// `ATTACH` deixaria o SQL da interface criar arquivos em qualquer pasta.
    #[test]
    fn cannot_attach_another_file() {
        let (dir, database) = open("attach");
        let other = dir.0.join("outro.db");
        let sql = format!("ATTACH DATABASE '{}' AS outro", other.display());
        assert!(database.query(&sql, &[]).is_err());
        assert!(!other.exists());
    }
}
