#!/bin/sh
# imp.sh PORT FILE DBPATH -> prints preview url
P=$1; F=$2; DB=$3; J=${TMPDIR:-/tmp}/vb-jar-$P.txt
loc=$(curl -s -b $J -F "layout=@$F;type=application/json" -H "Origin: http://localhost:$P" http://localhost:$P/vuuut/builder/import/ -D - -o ${TMPDIR:-/tmp}/vb-imp-body.txt | grep -i '^location' | tr -d '\r' | awk '{print $2}')
echo "loc $loc"
id=$(echo $loc | sed -n 's|.*/posts/\([a-f0-9]*\)/builder/.*|\1|p')
[ -z "$id" ] && { grep -o 'flash[^"]*' ${TMPDIR:-/tmp}/vb-imp-body.txt | head -3; exit 1; }
u=$(sqlite3 $DB "select uuid from posts where id='$id'")
echo "http://localhost:$P/p/$u/"
