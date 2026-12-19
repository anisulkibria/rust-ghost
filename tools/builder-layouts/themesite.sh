#!/bin/sh
# themesite.sh THEME PORT -> fresh scratch site with THEME active and its demo; imports its layout; prints home + layout urls
T=$1; P=$2; D=${TMPDIR:-/tmp}/vt; mkdir -p $D; DB=$D/$T.db
# a scratch content folder with the repo themes copied in, so uploads never land in the repo
SC=${VB_CONTENT:-${TMPDIR:-/tmp}/vb-content}; mkdir -p $SC/themes
HERE=$(cd "$(dirname "$0")" && pwd); cd "$HERE/../.."
rsync -a --delete content/themes/ $SC/themes/
free() { kill $(lsof -tiTCP:$P -sTCP:LISTEN) 2>/dev/null; while lsof -tiTCP:$P -sTCP:LISTEN >/dev/null; do sleep 0.5; done; }
up() { n=0; until curl -s -o /dev/null http://localhost:$P/ || [ $n -gt 120 ]; do sleep 0.5; n=$((n+1)); done; }
free; rm -f $DB $DB-*
export VUUUT_BW_SCRATCH=1 VUUUT_PATHS__CONTENT_PATH=$SC VUUUT_DATABASE__CONNECTION__FILENAME=$DB VUUUT_URL=http://127.0.0.1:$P VUUUT_SERVER__PORT=$P
nohup ./target/release/vuuut > $D/$T.log 2>&1 &
up
sh $HERE/login.sh $P >/dev/null
free
./target/release/vuuut seed-theme-demo --theme $T >> $D/$T.log 2>&1
sqlite3 $DB "update settings set value='$T' where key='active_theme'"
nohup ./target/release/vuuut >> $D/$T.log 2>&1 &
up
sh $HERE/login.sh $P >/dev/null
sh $HERE/imp.sh $P content/themes/$T/builder/$T-homepage.json $DB | tail -1
