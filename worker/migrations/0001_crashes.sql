-- How often Tasklumen crashed in the same place on the same day. No row belongs to one PC.
CREATE TABLE crashes (
  day TEXT NOT NULL,
  version TEXT NOT NULL,
  arch TEXT NOT NULL,
  windows TEXT NOT NULL,
  place TEXT NOT NULL,
  reports INTEGER NOT NULL,
  PRIMARY KEY (day, version, arch, windows, place)
) STRICT, WITHOUT ROWID;
