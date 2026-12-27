-- Revisions and their records. Both are only ever added. What follows from them
-- is derived by the program and never stored.
CREATE TABLE revision (
  number INTEGER PRIMARY KEY CHECK (number > 0),
  note   TEXT NOT NULL
) STRICT;

CREATE TABLE record (
  position INTEGER PRIMARY KEY,
  revision INTEGER NOT NULL REFERENCES revision,
  content  TEXT NOT NULL CHECK (json_valid(content))
) STRICT;
CREATE INDEX record_revision ON record (revision);

-- These stop other programs from changing the past by accident.
CREATE TRIGGER revision_unchanged BEFORE UPDATE ON revision
BEGIN SELECT RAISE(ABORT, 'revisions are never changed'); END;
CREATE TRIGGER revision_kept BEFORE DELETE ON revision
BEGIN SELECT RAISE(ABORT, 'revisions are never deleted'); END;
CREATE TRIGGER record_unchanged BEFORE UPDATE ON record
BEGIN SELECT RAISE(ABORT, 'records are never changed'); END;
CREATE TRIGGER record_kept BEFORE DELETE ON record
BEGIN SELECT RAISE(ABORT, 'records are never deleted'); END;
