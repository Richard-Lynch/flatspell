-- Seed a single opt-in save and its previous revision. No player data.
PRAGMA page_size=4096;
PRAGMA application_id=1179865164;
PRAGMA user_version=1;
CREATE TABLE settings (
  name TEXT PRIMARY KEY,
  value TEXT NOT NULL
) STRICT, WITHOUT ROWID;
INSERT INTO settings VALUES ('slot', 'Local server');
CREATE TABLE saves (
  slot TEXT PRIMARY KEY CHECK (slot IN ('current', 'backup')),
  revision TEXT NOT NULL CHECK (length(revision) = 32),
  payload BLOB NOT NULL CHECK (length(payload) BETWEEN 1 AND 65536)
) STRICT, WITHOUT ROWID;
