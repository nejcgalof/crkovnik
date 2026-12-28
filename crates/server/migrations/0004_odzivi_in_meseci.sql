-- Zmagovalci tudi za koledarski mesec. Omejitve stolpca SQLite ne zna
-- spremeniti, zato tabelo prepišemo.
CREATE TABLE all_winners (
    group_id   TEXT NOT NULL REFERENCES groups (id) ON DELETE CASCADE,
    period     TEXT NOT NULL CHECK (period IN ('day', 'week', 'month')),
    start_date TEXT NOT NULL,
    player_id  TEXT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    points     INTEGER NOT NULL,
    PRIMARY KEY (group_id, period, start_date, player_id)
) STRICT, WITHOUT ROWID;
INSERT INTO all_winners SELECT group_id, period, start_date, player_id, points FROM winners;
DROP TABLE winners;
ALTER TABLE all_winners RENAME TO winners;

-- Odziv na rezultat vidi samo skupina, v kateri je nastal; vsak ima enega.
CREATE TABLE reactions (
    group_id   TEXT NOT NULL REFERENCES groups (id) ON DELETE CASCADE,
    date       TEXT NOT NULL,
    player_id  TEXT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    reactor_id TEXT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    kind       TEXT NOT NULL CHECK (kind IN ('bravo', 'funny', 'wow')),
    PRIMARY KEY (group_id, date, player_id, reactor_id)
) STRICT, WITHOUT ROWID;
