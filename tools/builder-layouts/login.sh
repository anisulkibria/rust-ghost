#!/bin/sh
# login.sh PORT -> cookie jar $TMPDIR/vb-jar-PORT.txt (sets up the scratch owner on first use)
P=$1; J=${TMPDIR:-/tmp}/vb-jar-$P.txt
curl -s -X POST http://localhost:$P/vuuut/api/admin/authentication/setup/ -H 'Content-Type: application/json' -H "Origin: http://localhost:$P" -d '{"setup":[{"name":"Scratch Owner","email":"owner@scratch.test","password":"scratch-pass-2026!","blogTitle":"Scratch"}]}' -o /dev/null
curl -s -c $J -X POST http://localhost:$P/vuuut/api/admin/session/ -H 'Content-Type: application/json' -H "Origin: http://localhost:$P" -d '{"email":"owner@scratch.test","password":"scratch-pass-2026!"}' -o /dev/null -w "login %{http_code}\n"
