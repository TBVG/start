-- First-party Streept spatial graph.
--
-- The scene layer is optimized for rendering. These tables are the normalized
-- navigation source of truth for road topology, lanes, junctions and
-- restrictions. Every row is immutable within a dataset_version so a route
-- can be reproduced against the exact map that produced it.

CREATE TABLE spatial_dataset_versions (
    dataset_version VARCHAR(160) PRIMARY KEY,
    region VARCHAR(160) NOT NULL,
    source VARCHAR(80) NOT NULL DEFAULT 'osm',
    source_sha256 VARCHAR(64),
    schema_version INT NOT NULL DEFAULT 1,
    generated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    status VARCHAR(24) NOT NULL DEFAULT 'active'
        CHECK (status IN ('building', 'active', 'retired'))
);

CREATE INDEX idx_spatial_dataset_region_status
    ON spatial_dataset_versions (region, status);

CREATE TABLE spatial_nodes (
    dataset_version VARCHAR(160) NOT NULL REFERENCES spatial_dataset_versions(dataset_version) ON DELETE CASCADE,
    node_id BIGINT NOT NULL,
    location GEOGRAPHY(POINT, 4326) NOT NULL,
    elevation_m DOUBLE PRECISION,
    tags JSONB NOT NULL DEFAULT '{}'::jsonb,
    PRIMARY KEY (dataset_version, node_id)
);
CREATE INDEX idx_spatial_nodes_location ON spatial_nodes USING GIST (location);

CREATE TABLE spatial_ways (
    dataset_version VARCHAR(160) NOT NULL REFERENCES spatial_dataset_versions(dataset_version) ON DELETE CASCADE,
    way_id BIGINT NOT NULL,
    name TEXT,
    highway VARCHAR(80),
    lanes INT,
    oneway BOOLEAN NOT NULL DEFAULT false,
    oneway_reverse BOOLEAN NOT NULL DEFAULT false,
    maxspeed_kph DOUBLE PRECISION,
    surface VARCHAR(80),
    smoothness VARCHAR(80),
    bridge BOOLEAN NOT NULL DEFAULT false,
    tunnel BOOLEAN NOT NULL DEFAULT false,
    lit BOOLEAN NOT NULL DEFAULT false,
    toll BOOLEAN NOT NULL DEFAULT false,
    geometry GEOGRAPHY(LINESTRING, 4326) NOT NULL,
    tags JSONB NOT NULL DEFAULT '{}'::jsonb,
    confidence DOUBLE PRECISION NOT NULL DEFAULT 1.0 CHECK (confidence >= 0 AND confidence <= 1),
    PRIMARY KEY (dataset_version, way_id)
);
CREATE INDEX idx_spatial_ways_geometry ON spatial_ways USING GIST (geometry);
CREATE INDEX idx_spatial_ways_highway ON spatial_ways (dataset_version, highway);

CREATE TABLE spatial_way_nodes (
    dataset_version VARCHAR(160) NOT NULL REFERENCES spatial_dataset_versions(dataset_version) ON DELETE CASCADE,
    way_id BIGINT NOT NULL,
    sequence_no INT NOT NULL,
    node_id BIGINT NOT NULL,
    PRIMARY KEY (dataset_version, way_id, sequence_no),
    FOREIGN KEY (dataset_version, way_id) REFERENCES spatial_ways(dataset_version, way_id) ON DELETE CASCADE,
    FOREIGN KEY (dataset_version, node_id) REFERENCES spatial_nodes(dataset_version, node_id) ON DELETE CASCADE
);
CREATE INDEX idx_spatial_way_nodes_node ON spatial_way_nodes (dataset_version, node_id);

CREATE TABLE spatial_lanes (
    dataset_version VARCHAR(160) NOT NULL REFERENCES spatial_dataset_versions(dataset_version) ON DELETE CASCADE,
    way_id BIGINT NOT NULL,
    lane_index INT NOT NULL,
    direction VARCHAR(24) NOT NULL DEFAULT 'forward',
    indications TEXT[] NOT NULL DEFAULT '{}',
    change_policy VARCHAR(80),
    destination TEXT,
    confidence DOUBLE PRECISION NOT NULL DEFAULT 0.7 CHECK (confidence >= 0 AND confidence <= 1),
    PRIMARY KEY (dataset_version, way_id, lane_index, direction),
    FOREIGN KEY (dataset_version, way_id) REFERENCES spatial_ways(dataset_version, way_id) ON DELETE CASCADE
);

CREATE TABLE spatial_junctions (
    dataset_version VARCHAR(160) NOT NULL REFERENCES spatial_dataset_versions(dataset_version) ON DELETE CASCADE,
    junction_id BIGINT NOT NULL,
    node_id BIGINT NOT NULL,
    complexity VARCHAR(24) NOT NULL DEFAULT 'simple',
    signalized BOOLEAN NOT NULL DEFAULT false,
    connected_way_ids BIGINT[] NOT NULL DEFAULT '{}',
    location GEOGRAPHY(POINT, 4326) NOT NULL,
    PRIMARY KEY (dataset_version, junction_id),
    FOREIGN KEY (dataset_version, node_id) REFERENCES spatial_nodes(dataset_version, node_id)
);
CREATE INDEX idx_spatial_junctions_location ON spatial_junctions USING GIST (location);

CREATE TABLE spatial_lane_connectors (
    dataset_version VARCHAR(160) NOT NULL REFERENCES spatial_dataset_versions(dataset_version) ON DELETE CASCADE,
    connector_id BIGINT NOT NULL,
    junction_id BIGINT NOT NULL,
    from_way_id BIGINT NOT NULL,
    from_lane_index INT NOT NULL,
    to_way_id BIGINT NOT NULL,
    to_lane_index INT NOT NULL,
    relation VARCHAR(32) NOT NULL,
    confidence DOUBLE PRECISION NOT NULL DEFAULT 0.55 CHECK (confidence >= 0 AND confidence <= 1),
    PRIMARY KEY (dataset_version, connector_id),
    FOREIGN KEY (dataset_version, junction_id) REFERENCES spatial_junctions(dataset_version, junction_id)
);
CREATE INDEX idx_spatial_lane_connectors_from ON spatial_lane_connectors (dataset_version, from_way_id, from_lane_index);
CREATE INDEX idx_spatial_lane_connectors_to ON spatial_lane_connectors (dataset_version, to_way_id, to_lane_index);

CREATE TABLE spatial_turn_restrictions (
    dataset_version VARCHAR(160) NOT NULL REFERENCES spatial_dataset_versions(dataset_version) ON DELETE CASCADE,
    relation_id BIGINT NOT NULL,
    restriction VARCHAR(80) NOT NULL,
    from_way_ids BIGINT[] NOT NULL DEFAULT '{}',
    to_way_ids BIGINT[] NOT NULL DEFAULT '{}',
    via_node_ids BIGINT[] NOT NULL DEFAULT '{}',
    via_way_ids BIGINT[] NOT NULL DEFAULT '{}',
    except_modes TEXT,
    PRIMARY KEY (dataset_version, relation_id)
);
CREATE INDEX idx_spatial_restrictions_from ON spatial_turn_restrictions USING GIN (from_way_ids);
CREATE INDEX idx_spatial_restrictions_to ON spatial_turn_restrictions USING GIN (to_way_ids);

COMMENT ON TABLE spatial_dataset_versions IS 'Immutable version boundary for Streept-owned spatial datasets.';
COMMENT ON TABLE spatial_ways IS 'Normalized navigable road graph edges derived from regional source data.';
COMMENT ON TABLE spatial_lanes IS 'Lane-level routing attributes; missing rows mean lane data is unknown, not that every lane is valid.';
COMMENT ON TABLE spatial_lane_connectors IS 'Physical lane-to-lane transitions at shared-node junctions.';
COMMENT ON TABLE spatial_turn_restrictions IS 'OSM turn restrictions normalized for route decision enforcement.';
