#!/bin/bash
# Makes VANTA's own map, one file of vector tiles: map/build.sh <work folder> <vanta-map.pmtiles>
# The work folder has kuwait.osm.pbf, which `vanta-index build` cuts out of the Gulf's file. What is fetched stays there for next time.
# Needs Java 21, tile-join (package tippecanoe) and ogr2ogr (package gdal-bin).
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
work=$(realpath "$1") out=$(realpath -m "$2")
box=(46.5 28.45 48.95 30.15)
most=$((40 * 1024 * 1024))
agent="open-index-builder/1.0 (automated; follows robots.txt)"
mkdir -p "$work/map/ne"
cd "$work/map"

# fetch <address> <file>: whole or not at all
fetch() {
  [ -s "$2" ] && return
  curl --fail --silent --show-error --location --proto =https --proto-redir =https --retry 2 --user-agent "$agent" --output "$2.part" "$1"
  mv "$2.part" "$2"
}

fetch https://github.com/onthegomap/planetiler/releases/download/v0.9.3/planetiler.jar planetiler.jar
echo "8e900f1c07c06fbb30c3bacfd3c0616e5c57956d437d3d4a636d3b13f9a97281  planetiler.jar" | sha256sum --check --quiet
for name in ocean lakes rivers_lake_centerlines admin_0_boundary_lines_land admin_0_countries populated_places; do
  fetch "https://raw.githubusercontent.com/nvkelso/natural-earth-vector/v5.1.2/geojson/ne_50m_$name.geojson" "ne/ne_50m_$name.geojson"
done

# The sea changes little and its file is large: once in two months is enough, and only Kuwait's piece is kept.
find . -name sea.geojson -mtime +60 -delete
if [ ! -s sea.geojson ]; then
  sea=https://osmdata.openstreetmap.de
  if curl --silent --user-agent "$agent" "$sea/robots.txt" | grep -qiE '^disallow: */(download.*)?[[:space:]]*$'; then
    echo "$sea doesn't want programs any more" >&2
    exit 1
  fi
  fetch "$sea/download/water-polygons-split-3857.zip" sea.zip
  ogr2ogr -f GeoJSON -t_srs EPSG:4326 -clipdst "${box[@]}" -spat_srs EPSG:4326 -spat "${box[@]}" sea.geojson.part /vsizip/sea.zip/water-polygons-split-3857/water_polygons.shp
  mv sea.geojson.part sea.geojson
  rm sea.zip
fi
echo "{\"type\":\"FeatureCollection\",\"features\":[{\"type\":\"Feature\",\"properties\":{},\"geometry\":{\"type\":\"Polygon\",\"coordinates\":[[[${box[0]},${box[1]}],[${box[2]},${box[1]}],[${box[2]},${box[3]}],[${box[0]},${box[3]}],[${box[0]},${box[1]}]]]}}]}" >area.geojson

tiles() { java -Xmx3g -jar planetiler.jar "$@" --force --tmpdir="$work/map/tmp" >"$work/map/planetiler.log" 2>&1 || { tail -40 "$work/map/planetiler.log"; exit 1; }; }
tiles "$here/world.yml" --from=ne --bounds=world --minzoom=0 --maxzoom=5 --output=world.pmtiles
tiles "$here/kuwait.yml" --osm_path="$work/kuwait.osm.pbf" --sea_path=sea.geojson --area_path=area.geojson \
  --bounds="$(IFS=,; echo "${box[*]}")" --minzoom=6 --maxzoom=14 --output=kuwait.pmtiles
tile-join --force --quiet --no-tile-size-limit --name "VANTA map" \
  --attribution '<a href="https://www.openstreetmap.org/copyright">© OpenStreetMap contributors</a>' --output joined.pmtiles world.pmtiles kuwait.pmtiles

size=$(stat -c %s joined.pmtiles)
echo "world $(stat -c %s world.pmtiles), kuwait $(stat -c %s kuwait.pmtiles), together $size bytes"
[ "$size" -le "$most" ] || { echo "The map is larger than 40 MB" >&2; exit 1; }
mv joined.pmtiles "$out"
# What is in it, for eyes that can't see the file: pieces of each layer in the tiles of Kuwait nearest to the ground, and how many have names.
tippecanoe-decode -c -Z14 -z14 "$out" | awk '
  { split($0, part, "\"layer\": \""); split(part[2], layer, "\""); l = layer[1]; all[l]++; ar[l] += /"name:ar": "/; en[l] += /"name:en": "/; high[l] += /"render_height": / }
  END { for (l in all) printf "  %s: %d pieces, %d with an Arabic name, %d with an English one, %d with a height\n", l, all[l], ar[l], en[l], high[l] }' | sort
echo "  The middle of Kuwait City: $(tippecanoe-decode -c "$out" 14 10375 6792 | grep -o '"name\(:en\)\?": "[^"]*"' | cut -d'"' -f4 | sort -u | head -25 | paste -sd'|')"
rm -rf tmp world.pmtiles kuwait.pmtiles
