#!/bin/bash
set -x

export RUSTFLAGS="-A warnings"
RUN="cargo run -q --"

# echo "=== Package stats ==="
# $RUN package express -p last-month
# $RUN package lodash -p last-month
# $RUN package react -p last-month
# $RUN package @babel/core -p last-month
# $RUN package @types/node -p last-month

# echo -e "\n=== Different outputs ==="
# echo "-- JSON --"
# $RUN package express -p last-month -o json
# echo -e "\n-- CSV --"
# $RUN package express -p last-month -o csv


echo -e "\n-- Chart --"
$RUN package express -p last-day --chart
$RUN package express -p last-week --chart
$RUN package express -p last-month --chart
$RUN package express -p last-year --chart

# echo -e "\n=== User stats ==="
# $RUN user sindresorhus -p last-month
# $RUN user tj -p last-month

# echo -e "\n=== Top packages ==="
# $RUN top -p last-month
# $RUN top 5 -p last-month
# $RUN top 20 -p last-month

# echo -e "\n=== Compare packages ==="
# $RUN compare react vue -p last-month
# $RUN compare express fastify koa -p last-month
# $RUN compare lodash underscore -p last-month
# echo -e "\n-- Compare JSON --"
# $RUN compare react vue -p last-month -o json
# echo -e "\n-- Compare Chart --"
# $RUN compare react vue svelte -p last-month --chart
