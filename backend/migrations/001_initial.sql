-- Players
CREATE TABLE IF NOT EXISTS players (
    id          TEXT PRIMARY KEY,
    username    TEXT NOT NULL UNIQUE,
    token       TEXT NOT NULL UNIQUE,
    latitude    DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    longitude   DOUBLE PRECISION NOT NULL DEFAULT 0.0,
    last_seen   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Item templates define what CAN exist
CREATE TABLE IF NOT EXISTS item_templates (
    id          SERIAL PRIMARY KEY,
    name        TEXT NOT NULL,
    description TEXT NOT NULL,
    rarity      TEXT NOT NULL CHECK(rarity IN ('common','uncommon','rare','epic','legendary')),
    sprite_name TEXT NOT NULL,
    base_value  INTEGER NOT NULL DEFAULT 1,
    category    TEXT NOT NULL DEFAULT 'image',
    attributes  JSONB NOT NULL DEFAULT '[]'
);

-- Spawned items currently active on the map
CREATE TABLE IF NOT EXISTS spawned_items (
    id              TEXT PRIMARY KEY,
    template_id     INTEGER NOT NULL REFERENCES item_templates(id),
    latitude        DOUBLE PRECISION NOT NULL,
    longitude       DOUBLE PRECISION NOT NULL,
    geohash         TEXT NOT NULL,
    spawned_at      TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at      TIMESTAMPTZ NOT NULL,
    collected_by    TEXT REFERENCES players(id),
    collected_at    TIMESTAMPTZ
);

CREATE INDEX IF NOT EXISTS idx_spawned_geohash ON spawned_items(geohash);
CREATE INDEX IF NOT EXISTS idx_spawned_active ON spawned_items(collected_by, expires_at);

-- Player inventory
CREATE TABLE IF NOT EXISTS inventory (
    id              TEXT PRIMARY KEY,
    player_id       TEXT NOT NULL REFERENCES players(id),
    template_id     INTEGER NOT NULL REFERENCES item_templates(id),
    spawned_item_id TEXT NOT NULL REFERENCES spawned_items(id),
    collected_at    TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    latitude        DOUBLE PRECISION NOT NULL,
    longitude       DOUBLE PRECISION NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_inventory_player ON inventory(player_id);

-- Spawn cooldown tracking per geohash cell
CREATE TABLE IF NOT EXISTS spawn_cooldowns (
    geohash         TEXT PRIMARY KEY,
    last_spawn_at   TIMESTAMPTZ NOT NULL,
    item_count      INTEGER NOT NULL DEFAULT 0
);

-- Seed item templates (skip if already seeded)
INSERT INTO item_templates (name, description, rarity, sprite_name, base_value, attributes) VALUES
    ('Quantum Crystal', 'A shimmering crystal that bends light.', 'common', 'common_crystal', 1, '[{"trait_type":"Element","value":"Light"},{"trait_type":"Era","value":"Quantum"}]'),
    ('Void Shard', 'A fragment of compressed darkness.', 'common', 'common_crystal', 1, '[{"trait_type":"Element","value":"Dark"},{"trait_type":"Era","value":"Void"}]'),
    ('Temporal Compass', 'Points toward moments lost in time.', 'uncommon', 'rare_artifact', 3, '[{"trait_type":"Element","value":"Time"},{"trait_type":"Era","value":"Ancient"}]'),
    ('Ethereal Lens', 'Reveals hidden layers of reality.', 'rare', 'rare_artifact', 10, '[{"trait_type":"Element","value":"Aether"},{"trait_type":"Era","value":"Forgotten"}]'),
    ('Celestial Relic', 'An artifact from the first star.', 'epic', 'epic_relic', 50, '[{"trait_type":"Element","value":"Stellar"},{"trait_type":"Era","value":"Primordial"}]'),
    ('Genesis Essence', 'The raw material of creation itself.', 'legendary', 'legendary_essence', 200, '[{"trait_type":"Element","value":"Genesis"},{"trait_type":"Era","value":"Origin"}]')
ON CONFLICT DO NOTHING;
