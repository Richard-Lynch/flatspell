"""Rebuild and validate the empty, versioned SQLite seed. No mutable data in git."""
from contextlib import closing, contextmanager
import os
from pathlib import Path
import shutil
import sqlite3
import sys
from tempfile import TemporaryDirectory

HERE = Path(__file__).resolve().parent
SCHEMA = HERE / "schema.sql"
SEED = HERE / "starter.sqlite3"
VERSION = 1
APP = 1179865164


@contextmanager
def database(path, mode="rw"):
    if path.parent.is_symlink() or path.is_symlink() or not path.is_file() or path.stat().st_nlink != 1:
        raise ValueError("Expected a private regular SQLite file")
    with closing(sqlite3.connect(path.absolute().as_uri() + "?mode=" + mode, uri=True, timeout=3)) as conn:
        conn.execute("PRAGMA trusted_schema=OFF")
        yield conn


def inspect(path, empty=False):
    if not path.is_file() or path.is_symlink():
        raise ValueError("Expected a regular SQLite file")
    # First live connection must be able to recover an interrupted rollback journal.
    with database(path, "ro" if empty else "rw") as conn:
        if (conn.execute("PRAGMA application_id").fetchone() != (APP,)
                or conn.execute("PRAGMA user_version").fetchone() != (VERSION,)):
            raise ValueError("Unsupported Flatspell database. Preserve a copy and check docs/saves.md")
        if conn.execute("PRAGMA quick_check").fetchone() != ("ok",):
            raise ValueError("SQLite reported a damaged database")
        if conn.execute("SELECT name, value FROM settings").fetchall() != [("slot", "Local server")]:
            raise ValueError("Unexpected database settings")
        conn.execute("SELECT slot, revision, payload FROM saves LIMIT 0")
        if empty and conn.execute("SELECT COUNT(*) FROM saves").fetchone() != (0,):
            raise ValueError("Starter databases cannot contain saves")
        return list(conn.iterdump()) if empty else None


def seed(path):
    """Copy into a new private file once. A racing process must never replace live saves."""
    inspect(SEED, empty=True)
    path.parent.mkdir(parents=True, mode=0o700, exist_ok=True)
    if path.parent.is_symlink() or path.is_symlink():
        raise ValueError("Refusing a linked database or storage folder")
    if not path.exists():
        with TemporaryDirectory(dir=path.parent) as tmp:
            temp = Path(tmp) / "starter"
            shutil.copyfile(SEED, temp)
            temp.chmod(0o600)
            try:
                os.link(temp, path)
            except FileExistsError:
                pass
    inspect(path)
    with database(path) as conn:
        with database(SEED, "ro") as reference:
            schema = "SELECT name, sql FROM sqlite_schema ORDER BY name"
            if conn.execute(schema).fetchall() != reference.execute(schema).fetchall():
                raise ValueError("The database needs migration. Existing data has been kept")


def starter(rebuild):
    with TemporaryDirectory() as tmp:
        fresh = Path(tmp) / "starter.sqlite3"
        with closing(sqlite3.connect(fresh)) as conn:
            conn.executescript(SCHEMA.read_text(encoding="utf-8"))
        expected = inspect(fresh, empty=True)
        if rebuild:
            if SEED.is_symlink():
                raise ValueError("Refusing a linked starter")
            if SEED.exists():
                # Allow an empty previous schema on an intentional version upgrade.
                with database(SEED, "ro") as old:
                    if (old.execute("PRAGMA application_id").fetchone() != (APP,)
                            or old.execute("SELECT COUNT(*) FROM saves").fetchone() != (0,)):
                        raise ValueError("Refusing to overwrite a non-starter database")
            shutil.copyfile(fresh, SEED)
        # SQLite records its own library version in the file header.
        # Compare schema and rows across platforms, plus all bytes except for this field.
        if inspect(SEED, empty=True) != expected:
            raise ValueError("The seed differs from schema.sql. Run make db-seed")
        saved = SEED.read_bytes()
        built = fresh.read_bytes()
        if saved[:96] + saved[100:] != built[:96] + built[100:] or len(saved) != len(built):
            raise ValueError("Unexpected seed file content")
        print(f"SQLite starter v{VERSION} verified with zero player records")


if __name__ == "__main__":
    if sys.argv[1:] not in (["build"], ["check"]):
        sys.exit("Use make db-seed or make test-seed")
    starter(sys.argv[1] == "build")
