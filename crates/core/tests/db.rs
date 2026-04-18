use agent_wiki_core::db::Database;
use tempfile::tempdir;

#[test]
fn database_bootstrap_creates_expected_tables() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("agent-wiki.db")).unwrap();
    let tables = db.table_names().unwrap();

    assert!(tables.contains(&"jobs".to_string()));
    assert!(tables.contains(&"sources".to_string()));
    assert!(tables.contains(&"reviews".to_string()));
}
