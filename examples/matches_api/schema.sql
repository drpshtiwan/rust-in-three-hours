CREATE TABLE IF NOT EXISTS teams (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS matches (
    id INTEGER PRIMARY KEY,
    home_team_id INTEGER NOT NULL REFERENCES teams(id),
    away_team_id INTEGER NOT NULL REFERENCES teams(id),
    kickoff_at TEXT NOT NULL,
    status TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS goals (
    id INTEGER PRIMARY KEY,
    match_id INTEGER NOT NULL REFERENCES matches(id),
    team_id INTEGER NOT NULL REFERENCES teams(id),
    minute INTEGER NOT NULL,
    player TEXT NOT NULL
);
INSERT OR IGNORE INTO teams (id, name) VALUES
    (1, 'Arsenal'), (2, 'Chelsea'), (3, 'Liverpool'), (4, 'Everton');
INSERT OR IGNORE INTO matches (id, home_team_id, away_team_id, kickoff_at, status) VALUES
    (1, 1, 2, '2026-12-04 18:00', 'live'),
    (2, 3, 4, '2026-12-04 20:00', 'scheduled'),
    (3, 2, 3, '2026-12-01 18:00', 'finished');
INSERT OR IGNORE INTO goals (id, match_id, team_id, minute, player) VALUES
    (1, 1, 1, 23, 'Ali'),
    (2, 1, 2, 51, 'Karwan'),
    (3, 3, 3, 77, 'Hemin');
