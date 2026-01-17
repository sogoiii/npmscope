#!/bin/bash
set -x

export RUSTFLAGS="-A warnings"
RUN="cargo run -q --"

# echo "=== Package stats ==="
# $RUN package express -p month
# $RUN package lodash -p month
# $RUN package react -p month
# $RUN package @babel/core -p month
# $RUN package @types/node -p month

# echo -e "\n=== Different outputs ==="
# echo "-- JSON --"
# $RUN package express -p month -o json
# echo -e "\n-- CSV --"
# $RUN package express -p month -o csv


echo -e "\n-- Chart --"
$RUN package express -p week --chart
$RUN package express -p month --chart
$RUN package express -p year --chart

# echo -e "\n=== User stats ==="
# $RUN user sindresorhus -p month
# $RUN user tj -p month

# echo -e "\n=== Top packages ==="
# $RUN top -p month
# $RUN top 5 -p month
# $RUN top 20 -p month

# echo -e "\n=== Compare packages ==="
# $RUN compare react vue -p month
# $RUN compare express fastify koa -p month
# $RUN compare lodash underscore -p month
# echo -e "\n-- Compare JSON --"
# $RUN compare react vue -p month -o json
# echo -e "\n-- Compare Chart --"
# $RUN compare react vue svelte -p month --chart
