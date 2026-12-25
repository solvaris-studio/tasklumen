-- How many equal reports arrived on a day. A row with one report is about one PC, and nothing in it says
-- which. PRIVACY.md lists these columns.
CREATE TABLE crashes (
  day TEXT NOT NULL,
  version TEXT NOT NULL,
  arch TEXT NOT NULL,
  windows TEXT NOT NULL,
  place TEXT NOT NULL,
  reports INTEGER NOT NULL,
  PRIMARY KEY (day, version, arch, windows, place)
) STRICT, WITHOUT ROWID;
