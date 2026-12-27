CREATE TABLE players (
    id            TEXT PRIMARY KEY,
    nickname      TEXT NOT NULL,
    token_hash    TEXT NOT NULL UNIQUE,
    recovery_hash TEXT NOT NULL UNIQUE,
    created_at    TEXT NOT NULL
) STRICT;

CREATE TABLE groups (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    invite_code TEXT NOT NULL UNIQUE,
    created_at  TEXT NOT NULL
) STRICT;

-- Rezultati štejejo za skupino od dneva pridružitve naprej.
CREATE TABLE memberships (
    group_id  TEXT NOT NULL REFERENCES groups (id) ON DELETE CASCADE,
    player_id TEXT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    joined_on TEXT NOT NULL,
    PRIMARY KEY (group_id, player_id)
) STRICT, WITHOUT ROWID;
CREATE INDEX memberships_by_player ON memberships (player_id);

CREATE TABLE daily_words (
    date TEXT PRIMARY KEY,
    word TEXT NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE guesses (
    player_id TEXT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    date      TEXT NOT NULL,
    attempt   INTEGER NOT NULL,
    word      TEXT NOT NULL,
    PRIMARY KEY (player_id, date, attempt)
) STRICT, WITHOUT ROWID;

CREATE TABLE results (
    player_id TEXT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    date      TEXT NOT NULL,
    solved    INTEGER NOT NULL,
    attempts  INTEGER NOT NULL,
    points    INTEGER NOT NULL,
    PRIMARY KEY (player_id, date)
) STRICT, WITHOUT ROWID;

-- Zmagovalci končanih dni in tednov. Iz te tabele bodo nastala tudi obvestila.
CREATE TABLE winners (
    group_id   TEXT NOT NULL REFERENCES groups (id) ON DELETE CASCADE,
    period     TEXT NOT NULL CHECK (period IN ('day', 'week')),
    start_date TEXT NOT NULL,
    player_id  TEXT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    points     INTEGER NOT NULL,
    PRIMARY KEY (group_id, period, start_date, player_id)
) STRICT, WITHOUT ROWID;
