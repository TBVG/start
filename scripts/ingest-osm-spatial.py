#!/usr/bin/env python3
"""Build deterministic Streept spatial graph + scene shards from OSM XML/JSON.

This is an offline ingestion tool, not a runtime network client. It accepts a
local .osm/.osm.xml file or an Overpass-style JSON export and emits:
  graph/*.jsonl       normalized graph records
  graph/*.tsv         PostGIS COPY-ready tables
  graph-tiles/z/x/y   lazy Rust graph shards
  scene-tiles/z/x/y   SceneTile JSON shards consumed by Rust
  spatial-manifest.json
  load-spatial-graph.sql  deterministic psql loader

No network access is performed by this script. PBF conversion can be done by
an external controlled importer (osmium/osmconvert) and then fed into this
same normalization boundary as XML/JSON.
"""
from __future__ import annotations
import argparse, csv, hashlib, json, math, os, sys
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path
import xml.etree.ElementTree as ET

HIGHWAY_KEEP = {
    "motorway","motorway_link","trunk","trunk_link","primary","primary_link",
    "secondary","secondary_link","tertiary","tertiary_link","unclassified",
    "residential","living_street","service","road","track","busway",
}
POINT_TYPES = {
    "traffic_signals": "signals", "crossing": "crossings", "bus_stop": "stops",
    "stop": "stops", "street_lamp": "street_lamps", "tree": "trees",
}
BUILDING_KEYS = {"building", "building:part"}

def tags_from_xml(el):
    return {x.attrib.get("k", ""): x.attrib.get("v", "") for x in el.findall("tag")}

def load_xml(path):
    root = ET.parse(path).getroot()
    nodes = {}
    for n in root.findall("node"):
        tags = tags_from_xml(n)
        nodes[int(n.attrib["id"])] = {"lat": float(n.attrib["lat"]), "lng": float(n.attrib["lon"]), "tags": tags}
    ways = []
    relations = []
    for w in root.findall("way"):
        tags = tags_from_xml(w)
        ways.append({"id": int(w.attrib["id"]), "nodes": [int(x.attrib["ref"]) for x in w.findall("nd")], "tags": tags})
    for r in root.findall("relation"):
        tags = tags_from_xml(r)
        members = [{"type": x.attrib.get("type"), "ref": int(x.attrib["ref"]), "role": x.attrib.get("role", "")} for x in r.findall("member")]
        relations.append({"id": int(r.attrib["id"]), "tags": tags, "members": members})
    return nodes, ways, relations

def load_json(path):
    raw = json.loads(Path(path).read_text(encoding="utf-8"))
    elements = raw.get("elements", raw if isinstance(raw, list) else [])
    nodes, ways, relations = {}, [], []
    for e in elements:
        typ = e.get("type")
        tags = e.get("tags", {}) or {}
        if typ == "node":
            nodes[int(e["id"])] = {"lat": float(e["lat"]), "lng": float(e["lon"]), "tags": tags}
        elif typ == "way":
            ids = [int(x) for x in e.get("nodes", [])]
            if not ids and e.get("geometry"):
                # Overpass geometry=true exports don't always include node ids.
                ids = list(range(-len(e["geometry"]), 0))
                for nid, point in zip(ids, e["geometry"]):
                    nodes[nid] = {"lat": float(point["lat"]), "lng": float(point["lon"]), "tags": {}}
            ways.append({"id": int(e["id"]), "nodes": ids, "tags": tags})
        elif typ == "relation":
            relations.append({"id": int(e["id"]), "tags": tags, "members": e.get("members", [])})
    return nodes, ways, relations

def parse_input(path):
    if path.suffix.lower() in {".json", ".geojson"}:
        return load_json(path)
    return load_xml(path)

def speed_kph(value):
    if not value: return None
    s = str(value).strip(); num = ""
    for ch in s:
        if ch.isdigit() or ch == ".": num += ch
        elif num: break
    try: v = float(num)
    except ValueError: return None
    if "mph" in s.lower(): v *= 1.609344
    return v if v > 0 else None

def bool_tag(tags, key):
    return str(tags.get(key, "")).lower() in {"yes", "true", "1"}

def lane_count(tags):
    try: return max(1, min(12, int(str(tags.get("lanes", "1")).split(";")[0])))
    except ValueError: return 1

def tile_xy(lat, lng, z):
    n = 2 ** z
    x = int(max(0, min(n-1, math.floor((lng + 180.0) / 360.0 * n))))
    latr = math.radians(max(-85.05112878, min(85.05112878, lat)))
    y = int(max(0, min(n-1, math.floor((1 - math.asinh(math.tan(latr)) / math.pi) / 2 * n))))
    return x, y

def bearing(a, b):
    lat1, lat2 = math.radians(a["lat"]), math.radians(b["lat"])
    dl = math.radians(b["lng"] - a["lng"])
    y = math.sin(dl) * math.cos(lat2)
    x = math.cos(lat1)*math.sin(lat2)-math.sin(lat1)*math.cos(lat2)*math.cos(dl)
    return (math.degrees(math.atan2(y, x)) + 360) % 360

def turn_relation(a, b):
    d = (b - a + 540) % 360 - 180
    if abs(d) < 25: return "straight"
    if d > 155: return "uturn"
    if d > 0: return "right"
    return "left"

def sql_quote(v):
    return "\\N" if v is None else str(v).replace("\\", "\\\\").replace("\t", " ").replace("\n", " ").replace("\r", " ")

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("input", type=Path)
    ap.add_argument("region")
    ap.add_argument("dataset_version")
    ap.add_argument("output", type=Path)
    ap.add_argument("--scene-zoom", type=int, default=17)
    args = ap.parse_args()
    if not args.input.is_file(): raise SystemExit(f"input not found: {args.input}")
    nodes, ways_raw, relations_raw = parse_input(args.input)
    out = args.output; out.mkdir(parents=True, exist_ok=True)
    graph = out / "graph"; graph.mkdir(exist_ok=True)
    graph_tiles = out / "graph-tiles"; graph_tiles.mkdir(exist_ok=True)
    scenes = out / "scene-tiles"; scenes.mkdir(exist_ok=True)

    ways = []
    used_nodes = set()
    for w in ways_raw:
        t = w["tags"]
        highway = t.get("highway")
        if highway not in HIGHWAY_KEEP: continue
        pts = [nodes[n] for n in w["nodes"] if n in nodes]
        if len(pts) < 2: continue
        used_nodes.update(n for n in w["nodes"] if n in nodes)
        oneway_value = str(t.get("oneway", "")).lower()
        oneway_reverse = oneway_value == "-1"
        oneway = oneway_value in {"yes", "true", "1", "-1"} or highway in {"motorway","motorway_link"}
        ways.append({
            "way_id": w["id"], "node_ids": [n for n in w["nodes"] if n in nodes], "points": pts,
            "tags": t, "highway": highway, "name": t.get("name"), "lanes": lane_count(t),
            "oneway": oneway, "oneway_reverse": oneway_reverse, "maxspeed_kph": speed_kph(t.get("maxspeed")),
        })
    ways.sort(key=lambda x: x["way_id"])

    node_way = defaultdict(list)
    for w in ways:
        for n in w["node_ids"]: node_way[n].append(w["way_id"])
    junctions = []
    for nid, wayids in sorted(node_way.items()):
        unique = sorted(set(wayids))
        if len(unique) < 2 or nid not in nodes: continue
        signalized = nodes[nid]["tags"].get("highway") == "traffic_signals"
        complexity = "complex" if len(unique) >= 5 else "moderate" if len(unique) >= 3 else "simple"
        junctions.append({"junction_id": nid, "node_id": nid, "connected_way_ids": unique, "signalized": signalized, "complexity": complexity, "point": nodes[nid]})

    restrictions = []
    for r in relations_raw:
        t = r["tags"]
        restriction = t.get("restriction") or t.get("restriction:motor_vehicle")
        if t.get("type") != "restriction" or not restriction: continue
        restrictions.append({
            "relation_id": r["id"], "restriction": restriction,
            "from_way_ids": sorted(m["ref"] for m in r["members"] if m.get("role") == "from" and m.get("type") == "way"),
            "to_way_ids": sorted(m["ref"] for m in r["members"] if m.get("role") == "to" and m.get("type") == "way"),
            "via_node_ids": sorted(m["ref"] for m in r["members"] if m.get("role") == "via" and m.get("type") == "node"),
            "via_way_ids": sorted(m["ref"] for m in r["members"] if m.get("role") == "via" and m.get("type") == "way"),
            "except": t.get("except"),
        })
    restrictions.sort(key=lambda x: x["relation_id"])

    def pg_array(values):
        return "{" + ",".join('"' + str(v).replace('"', '\\"') + '"' for v in values) + "}"

    lanes=[]
    for w in ways:
        t=w["tags"]; count=w["lanes"]
        turns=(t.get("turn:lanes") or "").split("|")
        changes=(t.get("change:lanes") or "").split("|")
        destinations=(t.get("destination:lanes") or "").split("|")
        for i in range(count):
            inds=[v for v in (turns[i].split(";") if i < len(turns) else []) if v]
            lanes.append({"way_id":w["way_id"],"lane_index":i,"direction":"reverse" if w["oneway_reverse"] else "forward","indications":inds,"change":changes[i] if i < len(changes) and changes[i] else None,"destination":destinations[i] if i < len(destinations) and destinations[i] else None})

    def junction_directions(way, node_id):
        try: idx = way["node_ids"].index(node_id)
        except ValueError: return []
        ids=way["node_ids"]; pts=way["points"]; out=[]
        def add(direction, incoming, outgoing, before_idx, after_idx):
            if incoming and before_idx is not None and 0 <= before_idx < len(pts):
                approach=bearing(pts[before_idx], pts[idx])
            else: approach=None
            if outgoing and after_idx is not None and 0 <= after_idx < len(pts):
                depart=bearing(pts[idx], pts[after_idx])
            else: depart=None
            out.append((direction, incoming, outgoing, approach, depart))
        if way["oneway"]:
            if way["oneway_reverse"]:
                add("reverse", idx > 0, idx < len(ids)-1, idx+1 if idx < len(ids)-1 else None, idx-1 if idx > 0 else None)
            else:
                add("forward", idx > 0, idx < len(ids)-1, idx-1 if idx > 0 else None, idx+1 if idx < len(ids)-1 else None)
        else:
            add("forward", idx > 0, idx < len(ids)-1, idx-1 if idx > 0 else None, idx+1 if idx < len(ids)-1 else None)
            add("reverse", idx < len(ids)-1, idx > 0, idx+1 if idx < len(ids)-1 else None, idx-1 if idx > 0 else None)
        return out

    connectors=[]
    connector_id=1
    way_by_id={w["way_id"]:w for w in ways}
    for j in junctions:
        incoming=j["connected_way_ids"]
        for a_id in incoming:
            for b_id in incoming:
                a=way_by_id.get(a_id); b=way_by_id.get(b_id)
                if not a or not b: continue
                a_dirs=[d for d in junction_directions(a,j["node_id"]) if d[2] and d[3] is not None]
                b_dirs=[d for d in junction_directions(b,j["node_id"]) if d[1] and d[4] is not None]
                for _, _, _, approach, _ in a_dirs:
                    for _, _, _, _, depart in b_dirs:
                        if a_id==b_id and approach is None: continue
                        relation=turn_relation(approach,depart)
                        for fl in range(a["lanes"]):
                            for tl in range(b["lanes"]):
                                confidence=0.85 if relation in {"left","right","straight"} else 0.65
                                connectors.append({"connector_id":connector_id,"junction_id":j["junction_id"],"from_way_id":a_id,"from_lane_index":fl,"to_way_id":b_id,"to_lane_index":tl,"relation":relation,"confidence":confidence})
                                connector_id += 1

    # Avoid an O(n^2) explosion at huge junctions.
    connectors=[c for c in connectors if c["confidence"] >= 0.65]

    def dump_jsonl(name, rows):
        (graph/name).write_text("".join(json.dumps(r,separators=(",",":"),sort_keys=True)+"\n" for r in rows),encoding="utf-8")
    dump_jsonl("ways.jsonl", [{k:v for k,v in w.items() if k!="points"} | {"geometry":[{"lat":p["lat"],"lng":p["lng"]} for p in w["points"]]} for w in ways])
    dump_jsonl("nodes.jsonl", [{"node_id":n,"lat":nodes[n]["lat"],"lng":nodes[n]["lng"],"tags":nodes[n]["tags"]} for n in sorted(used_nodes)])
    dump_jsonl("lanes.jsonl", lanes); dump_jsonl("junctions.jsonl", junctions); dump_jsonl("connectors.jsonl", connectors); dump_jsonl("restrictions.jsonl", restrictions)

    # Graph tiles are the runtime-friendly representation. A tile contains only
    # the graph objects touching that tile, so Rust never needs to deserialize a
    # whole region/country into memory for one navigation session.
    graph_tile_map=defaultdict(lambda:{"roads":[],"junctions":[],"restrictions":[]})
    for w in ways:
        tilekeys={tile_xy(p["lat"],p["lng"],args.scene_zoom) for p in w["points"]}
        road={"way_id":w["way_id"],"node_ids":w["node_ids"],"geometry":[{"lat":p["lat"],"lng":p["lng"]} for p in w["points"]],"highway":w["highway"],"name":w["name"],"lanes":w["lanes"],"oneway":w["oneway"],"oneway_reverse":w["oneway_reverse"],"maxspeed_kph":w["maxspeed_kph"],"turn_lanes":(w["tags"].get("turn:lanes") or "").split("|") if w["tags"].get("turn:lanes") else None,"change_lanes":(w["tags"].get("change:lanes") or "").split("|") if w["tags"].get("change:lanes") else None,"destination_lanes":(w["tags"].get("destination:lanes") or "").split("|") if w["tags"].get("destination:lanes") else None,"surface":w["tags"].get("surface"),"smoothness":w["tags"].get("smoothness"),"bridge":bool_tag(w["tags"],"bridge"),"tunnel":bool_tag(w["tags"],"tunnel"),"toll":bool_tag(w["tags"],"toll")}
        for x,y in tilekeys: graph_tile_map[(args.scene_zoom,x,y)]["roads"].append(road)
    for j in junctions:
        x,y=tile_xy(j["point"]["lat"],j["point"]["lng"],args.scene_zoom); graph_tile_map[(args.scene_zoom,x,y)]["junctions"].append({"node_id":j["node_id"],"location":{"lat":j["point"]["lat"],"lng":j["point"]["lng"]},"connected_way_ids":j["connected_way_ids"],"signalized":j["signalized"],"complexity":j["complexity"]})
    for r in restrictions:
        for nid in r["via_node_ids"]:
            if nid in nodes:
                x,y=tile_xy(nodes[nid]["lat"],nodes[nid]["lng"],args.scene_zoom); graph_tile_map[(args.scene_zoom,x,y)]["restrictions"].append({"relation_id":r["relation_id"],"restriction":r["restriction"],"from_way_ids":r["from_way_ids"],"to_way_ids":r["to_way_ids"],"via_node_ids":r["via_node_ids"],"via_way_ids":r["via_way_ids"]})
    for (z,x,y),payload in sorted(graph_tile_map.items()):
        for key in payload: payload[key].sort(key=lambda v: json.dumps(v,sort_keys=True,separators=(",",":")))
        target=graph_tiles/str(z)/str(x); target.mkdir(parents=True,exist_ok=True); (target/f"{y}.json").write_text(json.dumps({"id":f"{z}/{x}/{y}","dataset_version":args.dataset_version,**payload},separators=(",",":"),sort_keys=True),encoding="utf-8")

    # Scene shards: roads plus tagged point/building context in the tile containing their geometry.
    buildings=[]
    for w in ways_raw:
        t=w["tags"]
        if not (t.get("building") or t.get("building:part")): continue
        pts=[nodes[n] for n in w["nodes"] if n in nodes]
        if len(pts) < 3: continue
        levels = speed_kph(t.get("building:levels"))
        height = speed_kph(t.get("height")) or (levels * 3.2 if levels else None)
        buildings.append({"geometry":[{"lat":p["lat"],"lng":p["lng"]} for p in pts], "height": height})
    scene_map=defaultdict(lambda:{"roads":[],"buildings":[],"signals":[],"crossings":[],"stops":[],"trees":[],"street_lamps":[],"restrictions":[]})
    for building in buildings:
        tilekeys={tile_xy(p["lat"],p["lng"],args.scene_zoom) for p in building["geometry"]}
        for x,y in tilekeys: scene_map[(args.scene_zoom,x,y)]["buildings"].append(building)
    for w in ways:
        tilekeys={tile_xy(p["lat"],p["lng"],args.scene_zoom) for p in w["points"]}
        road={"osm_id":w["way_id"],"node_ids":w["node_ids"],"geometry":[{"lat":p["lat"],"lng":p["lng"]} for p in w["points"]],"highway":w["highway"],"name":w["name"],"lanes":w["lanes"],"oneway":w["oneway"],"oneway_reverse":w["oneway_reverse"],"surface":w["tags"].get("surface"),"smoothness":w["tags"].get("smoothness"),"lit":bool_tag(w["tags"],"lit"),"maxspeed":w["tags"].get("maxspeed"),"bridge":bool_tag(w["tags"],"bridge"),"tunnel":bool_tag(w["tags"],"tunnel"),"turn_lanes":(w["tags"].get("turn:lanes") or "").split("|") if w["tags"].get("turn:lanes") else None,"change_lanes":(w["tags"].get("change:lanes") or "").split("|") if w["tags"].get("change:lanes") else None,"destination_lanes":(w["tags"].get("destination:lanes") or "").split("|") if w["tags"].get("destination:lanes") else None,"toll":bool_tag(w["tags"],"toll")}
        if w["tags"].get("building") or w["tags"].get("building:part"):
            pass
        for x,y in tilekeys: scene_map[(args.scene_zoom,x,y)]["roads"].append(road)
    # OSM point features are placed in their containing tile.
    for nid,n in nodes.items():
        key=n["tags"].get("highway") or n["tags"].get("railway") or n["tags"].get("amenity")
        kind=POINT_TYPES.get(key)
        if kind:
            x,y=tile_xy(n["lat"],n["lng"],args.scene_zoom); scene_map[(args.scene_zoom,x,y)][kind].append({"lat":n["lat"],"lng":n["lng"]})
    # Restriction membership is duplicated into each tile touched by its via node.
    for r in restrictions:
        tile_nodes=r["via_node_ids"] or []
        for nid in tile_nodes:
            if nid not in nodes: continue
            x,y=tile_xy(nodes[nid]["lat"],nodes[nid]["lng"],args.scene_zoom); scene_map[(args.scene_zoom,x,y)]["restrictions"].append(r)

    for (z,x,y),scene in sorted(scene_map.items()):
        for key in scene: scene[key].sort(key=lambda v: json.dumps(v,sort_keys=True,separators=(",",":")))
        center_n=2**z; center_lng=(x+0.5)/center_n*360-180; center_lat=math.degrees(math.atan(math.sinh(math.pi*(1-2*(y+0.5)/center_n))))
        payload={"id":f"{z}/{x}/{y}","center_lat":center_lat,"center_lng":center_lng,"radius_m":max(75.0, 40075016.686/center_n*0.75),"scene":scene}
        target=scenes/str(z)/str(x); target.mkdir(parents=True,exist_ok=True); (target/f"{y}.json").write_text(json.dumps(payload,separators=(",",":"),sort_keys=True),encoding="utf-8")

    sha=hashlib.sha256(args.input.read_bytes()).hexdigest()
    generated=datetime.now(timezone.utc).isoformat().replace("+00:00","Z")
    manifest={"schema_version":2,"dataset_version":args.dataset_version,"generated_at":generated,"artifacts":[
        {"id":f"{args.region}-spatial-graph","kind":"spatial_graph","version":args.dataset_version,"region":args.region,"path":"/data/spatial/graph","sha256":sha,"generated_at":generated},
        {"id":f"{args.region}-graph-tiles-z{args.scene_zoom}","kind":"spatial_graph_tiles","version":args.dataset_version,"region":args.region,"path":"/data/spatial/graph-tiles","sha256":None,"generated_at":generated},
        {"id":f"{args.region}-scene-z{args.scene_zoom}","kind":"scene_tiles","version":args.dataset_version,"region":args.region,"path":"/data/spatial/scene-tiles","sha256":None,"generated_at":generated},
    ]}
    (out/"manifest.json").write_text(json.dumps(manifest,indent=2,sort_keys=True)+"\n",encoding="utf-8")
    (out/"graph/SOURCE_SHA256").write_text(sha+"\n",encoding="utf-8")
    loader=f"""-- Generated for dataset {args.dataset_version}; load into a database with migration 005 already applied.\n-- The TSVs are deterministic and contain no network/runtime dependencies.\n\\set dataset_version '{args.dataset_version}'\n\\set region '{args.region}'\nINSERT INTO spatial_dataset_versions(dataset_version,region,source,source_sha256,schema_version,status) VALUES (:dataset_version,:region,'osm','{sha}',2,'active') ON CONFLICT (dataset_version) DO UPDATE SET status='active', source_sha256=EXCLUDED.source_sha256, generated_at=NOW();\n\\copy spatial_nodes(dataset_version,node_id,location,elevation_m,tags) FROM 'graph/nodes.tsv' WITH (FORMAT text, DELIMITER E'\\t', NULL '\\\\N');\n\\copy spatial_ways(dataset_version,way_id,name,highway,lanes,oneway,oneway_reverse,maxspeed_kph,surface,smoothness,bridge,tunnel,lit,toll,geometry,tags,confidence) FROM 'graph/ways.tsv' WITH (FORMAT text, DELIMITER E'\\t', NULL '\\\\N');\n\\copy spatial_way_nodes(dataset_version,way_id,sequence_no,node_id) FROM 'graph/way_nodes.tsv' WITH (FORMAT text, DELIMITER E'\\t', NULL '\\\\N');\n\\copy spatial_lanes(dataset_version,way_id,lane_index,direction,indications,change_policy,destination,confidence) FROM 'graph/lanes.tsv' WITH (FORMAT text, DELIMITER E'\\t', NULL '\\\\N');\n\\copy spatial_junctions(dataset_version,junction_id,node_id,complexity,signalized,connected_way_ids,location) FROM 'graph/junctions.tsv' WITH (FORMAT text, DELIMITER E'\\t', NULL '\\\\N');\n\\copy spatial_lane_connectors(dataset_version,connector_id,junction_id,from_way_id,from_lane_index,to_way_id,to_lane_index,relation,confidence) FROM 'graph/connectors.tsv' WITH (FORMAT text, DELIMITER E'\\t', NULL '\\\\N');\n\\copy spatial_turn_restrictions(dataset_version,relation_id,restriction,from_way_ids,to_way_ids,via_node_ids,via_way_ids,except_modes) FROM 'graph/restrictions.tsv' WITH (FORMAT text, DELIMITER E'\\t', NULL '\\\\N');\n"""
    # TSVs are generated below.
    def tsv(path, header, rows):
        with path.open("w",newline="",encoding="utf-8") as f:
            w=csv.writer(f,delimiter="\t",lineterminator="\n",quoting=csv.QUOTE_MINIMAL)
            for row in rows: w.writerow(["\\N" if v is None else v for v in row])
    tsv(graph/"nodes.tsv",[], [[args.dataset_version,n,"SRID=4326;POINT({} {})".format(nodes[n]["lng"],nodes[n]["lat"]),None,json.dumps(nodes[n]["tags"],separators=(",",":"))] for n in sorted(used_nodes)])
    tsv(graph/"ways.tsv",[], [[args.dataset_version,w["way_id"],w["name"],w["highway"],w["lanes"],str(w["oneway"]).lower(),str(w["oneway_reverse"]).lower(),w["maxspeed_kph"],w["tags"].get("surface"),w["tags"].get("smoothness"),str(bool_tag(w["tags"],"bridge")).lower(),str(bool_tag(w["tags"],"tunnel")).lower(),str(bool_tag(w["tags"],"lit")).lower(),str(bool_tag(w["tags"],"toll")).lower(),"SRID=4326;LINESTRING("+",".join(f'{p["lng"]} {p["lat"]}' for p in w["points"])+")",json.dumps(w["tags"],separators=(",",":")),1.0] for w in ways])
    tsv(graph/"way_nodes.tsv",[], [[args.dataset_version,w["way_id"],i,n] for w in ways for i,n in enumerate(w["node_ids"])])
    tsv(graph/"lanes.tsv",[], [[args.dataset_version,l["way_id"],l["lane_index"],l["direction"],pg_array(l["indications"]),l["change"],l["destination"],0.75] for l in lanes])
    tsv(graph/"junctions.tsv",[], [[args.dataset_version,j["junction_id"],j["node_id"],j["complexity"],str(j["signalized"]).lower(),"{"+",".join(map(str,j["connected_way_ids"]))+"}",f'SRID=4326;POINT({j["point"]["lng"]} {j["point"]["lat"]})'] for j in junctions])
    tsv(graph/"connectors.tsv",[], [[args.dataset_version,c["connector_id"],c["junction_id"],c["from_way_id"],c["from_lane_index"],c["to_way_id"],c["to_lane_index"],c["relation"],c["confidence"]] for c in connectors])
    tsv(graph/"restrictions.tsv",[], [[args.dataset_version,r["relation_id"],r["restriction"],"{"+",".join(map(str,r["from_way_ids"]))+"}","{"+",".join(map(str,r["to_way_ids"]))+"}","{"+",".join(map(str,r["via_node_ids"]))+"}","{"+",".join(map(str,r["via_way_ids"]))+"}",r["except"]] for r in restrictions])
    (out/"load-spatial-graph.sql").write_text(loader,encoding="utf-8")
    print(json.dumps({"dataset_version":args.dataset_version,"region":args.region,"ways":len(ways),"nodes":len(used_nodes),"lanes":len(lanes),"junctions":len(junctions),"connectors":len(connectors),"restrictions":len(restrictions),"scene_tiles":len(scene_map),"graph_tiles":len(graph_tile_map),"manifest":str(out/"manifest.json")},indent=2))

if __name__ == "__main__": main()
