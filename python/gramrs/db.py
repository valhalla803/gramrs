"""Pure-Rust `redb` ACID embedded key-value database wrapper."""

from . import gramrs as _ext

_db = _ext.db

Database = _db.Database
DatabaseError = _db.DatabaseError
MultimapTable = _db.MultimapTable
ReadTransaction = _db.ReadTransaction
Table = _db.Table
WriteTransaction = _db.WriteTransaction
create = _db.create
open = _db.open
open_read_only = _db.open_read_only

__all__ = [
    "Database",
    "DatabaseError",
    "MultimapTable",
    "ReadTransaction",
    "Table",
    "WriteTransaction",
    "create",
    "open",
    "open_read_only",
]
