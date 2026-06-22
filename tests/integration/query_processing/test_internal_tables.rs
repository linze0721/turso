use crate::common::{ExecRows, TempDatabase};

#[turso_macros::test]
fn test_internal_sequence_tables_hidden_from_user_introspection(
    tmp_db: TempDatabase,
) -> anyhow::Result<()> {
    let conn = tmp_db.connect_limbo();

    conn.execute("CREATE TABLE app(id INTEGER PRIMARY KEY AUTOINCREMENT, val TEXT)")?;
    conn.execute("INSERT INTO app(val) VALUES ('one')")?;
    conn.execute("CREATE SEQUENCE user_seq START WITH 1 INCREMENT BY 1")?;
    let rows: Vec<(i64,)> = conn.exec_rows("SELECT nextval('user_seq')");
    assert_eq!(rows, vec![(1,)]);

    let app_tables: Vec<(String,)> =
        conn.exec_rows("SELECT name FROM sqlite_schema WHERE name = 'app'");
    assert_eq!(app_tables, vec![("app".to_string(),)]);

    let hidden_from_schema: Vec<(String,)> =
        conn.exec_rows("SELECT name FROM sqlite_schema WHERE name LIKE '__turso_internal_seq_%'");
    assert!(
        hidden_from_schema.is_empty(),
        "internal sequence backing tables must not be visible through sqlite_schema"
    );

    let hidden_from_master: Vec<(String,)> =
        conn.exec_rows("SELECT name FROM sqlite_master WHERE name LIKE '__turso_internal_seq_%'");
    assert!(
        hidden_from_master.is_empty(),
        "internal sequence backing tables must not be visible through sqlite_master"
    );

    let table_list: Vec<(String,)> = conn
        .exec_rows("SELECT name FROM pragma_table_list WHERE name LIKE '__turso_internal_seq_%'");
    assert!(
        table_list.is_empty(),
        "internal sequence backing tables must not be visible through PRAGMA table_list"
    );

    let direct = conn.execute("SELECT * FROM \"__turso_internal_seq_user_seq\"");
    assert!(
        direct.is_err(),
        "direct user reads of internal sequence backing tables should fail"
    );

    let table_info: Vec<(String,)> =
        conn.exec_rows("SELECT name FROM pragma_table_info('__turso_internal_seq_user_seq')");
    assert!(
        table_info.is_empty(),
        "internal sequence backing columns must not be visible through table_info"
    );

    let next_id: Vec<(i64,)> = conn.exec_rows("INSERT INTO app(val) VALUES ('two') RETURNING id");
    assert_eq!(next_id, vec![(2,)]);
    let next_seq: Vec<(i64,)> = conn.exec_rows("SELECT nextval('user_seq')");
    assert_eq!(next_seq, vec![(2,)]);

    Ok(())
}
