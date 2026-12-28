-- Vsak vzdevek ima lahko samo en igralec. Ključ je vzdevek z malimi črkami in
-- brez strešic (glej crkovnik_core::name::key), da ni hkrati »Žige« in »ziga«.
ALTER TABLE players ADD COLUMN name_key TEXT;

UPDATE players SET name_key =
    replace(replace(replace(replace(replace(
    replace(replace(replace(replace(replace(lower(nickname),
        'Č', 'c'), 'Š', 's'), 'Ž', 'z'), 'Ć', 'c'), 'Đ', 'd'),
        'č', 'c'), 'š', 's'), 'ž', 'z'), 'ć', 'c'), 'đ', 'd');

-- Podvojeno ime obdrži najstarejši račun; drugi ostanejo brez ključa in si ob
-- odprtju aplikacije izberejo novega.
UPDATE players SET name_key = NULL
WHERE EXISTS (
    SELECT 1 FROM players older
    WHERE older.name_key = players.name_key
      AND (older.created_at, older.id) < (players.created_at, players.id)
);

CREATE UNIQUE INDEX players_by_name ON players (name_key);

-- Vabilo izgine, ko ga igralec sprejme ali zavrne.
CREATE TABLE group_invites (
    player_id  TEXT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    group_id   TEXT NOT NULL REFERENCES groups (id) ON DELETE CASCADE,
    invited_by TEXT NOT NULL REFERENCES players (id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    PRIMARY KEY (player_id, group_id)
) STRICT, WITHOUT ROWID;
