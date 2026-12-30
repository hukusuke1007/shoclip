CREATE TABLE downloads (
  day TEXT NOT NULL,
  button TEXT NOT NULL,
  page TEXT NOT NULL,
  count INTEGER NOT NULL,
  PRIMARY KEY (day, button, page)
);
