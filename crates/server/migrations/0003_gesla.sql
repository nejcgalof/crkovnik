-- Račun odslej varuje geslo, kode za obnovitev ni več. Dosedanji računi in
-- skupine so bili samo poskusni, zato začnemo brez njih; pretekle besede
-- ostanejo, da se ne ponovijo.
DELETE FROM groups;
DELETE FROM players;
DROP TABLE players;

CREATE TABLE players (
    id                  TEXT PRIMARY KEY,
    nickname            TEXT NOT NULL,
    -- Vzdevek z malimi črkami in brez strešic (glej crkovnik_core::name::key).
    name_key            TEXT NOT NULL UNIQUE,
    token_hash          TEXT NOT NULL UNIQUE,
    -- Geslo s to soljo zgosti že telefon (Argon2id), tu pa je SHA-256 dobljenega
    -- ključa. Strežnik samega gesla nikoli ne vidi.
    password_salt       TEXT NOT NULL,
    password_hash       TEXT NOT NULL,
    -- Zaporedni napačni poskusi prijave in čas (Unix, v sekundah), do katerega je
    -- prijava ustavljena.
    login_failures      INTEGER NOT NULL DEFAULT 0,
    login_blocked_until INTEGER NOT NULL DEFAULT 0,
    created_at          TEXT NOT NULL
) STRICT;
