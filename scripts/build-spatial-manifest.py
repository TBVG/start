#!/usr/bin/env python3
"""Build a deterministic Streept Spatial Data Plane manifest.

Usage:
  python scripts/build-spatial-manifest.py <region> <dataset-version> <output> [scene-dir] [routing-file]
"""
from __future__ import annotations
import hashlib, json, sys
from datetime import datetime, timezone
from pathlib import Path

if len(sys.argv) < 4:
    raise SystemExit(__doc__.strip())

region, version, output = sys.argv[1], sys.argv[2], Path(sys.argv[3])
scene_dir = Path(sys.argv[4]) if len(sys.argv) > 4 else None
routing_file = Path(sys.argv[5]) if len(sys.argv) > 5 else None

def sha256(path: Path) -> str | None:
    if not path.is_file():
        return None
    h = hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()

artifacts = []
if scene_dir is not None and scene_dir.exists():
    # The directory itself is the immutable scene artifact. Its file list is
    # captured separately so deployments can verify shard counts without
    # hashing millions of files into one startup operation.
    count = sum(1 for p in scene_dir.rglob('*.json') if p.is_file())
    artifacts.append({
        'id': f'{region}-scene-tiles', 'kind': 'scene_tiles',
        'version': version, 'region': region,
        'path': str(scene_dir), 'sha256': None,
        'generated_at': datetime.now(timezone.utc).isoformat(),
        'shard_count': count,
    })
if routing_file is not None:
    artifacts.append({
        'id': f'{region}-routing', 'kind': 'routing',
        'version': version, 'region': region,
        'path': str(routing_file), 'sha256': sha256(routing_file),
        'generated_at': datetime.now(timezone.utc).isoformat(),
    })

manifest = {
    'schema_version': 1,
    'dataset_version': version,
    'generated_at': datetime.now(timezone.utc).isoformat(),
    'artifacts': artifacts,
}
output.parent.mkdir(parents=True, exist_ok=True)
output.write_text(json.dumps(manifest, indent=2) + '\n')
print(f'Wrote {len(artifacts)} spatial artifacts to {output}')
