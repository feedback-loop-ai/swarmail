#!/bin/bash
# mailslurper-observe.sh OUT BIN [LOADER]: start a pinned MailSlurper binary on a fresh store; record its prune options,
# every read route's answer for one multi-header message, and what DELETE /mail {"pruneCode":"all"} does.
set -u
L={landing}
OUT=$1; BIN=$2; LOADER=${3:-}
mkdir -p "$OUT/run/data"; cd "$OUT"
sha256sum "$BIN" ${LOADER:+"$LOADER"} | sed "s#$L/##" > binaries.sha256
freeport() { python3 -I -c 'import socket;s=socket.socket();s.bind(("127.0.0.1",0));print(s.getsockname()[1])'; }
UI=$(freeport); HTTP=$(freeport); SMTP=$(freeport)
cat > run/config.json <<C
{
  "wwwAddress": "127.0.0.1", "wwwPort": $UI,
  "serviceAddress": "127.0.0.1", "servicePort": $HTTP,
  "smtpAddress": "127.0.0.1", "smtpPort": $SMTP,
  "dbEngine": "SQLite", "dbDatabase": "$OUT/run/data/mailslurper.db",
  "maxWorkers": 1000, "autoStartBrowser": false
}
C
sed "s#$OUT#{out}#; s#: $UI,#: {ui_port},#; s#: $HTTP,#: {http_port},#; s#: $SMTP,#: {smtp_port},#" run/config.json > config.rendered.json
( cd run && exec ${LOADER:+"$LOADER"} "$BIN" ) > server.log 2>&1 &
PID=$!
B=http://127.0.0.1:$HTTP
for i in $(seq 1 100); do curl -s -o /dev/null "$B/mail?pageNumber=1" && break; sleep 0.1; done
step() { # step NAME curl-args...
  local name=$1; shift
  { echo "\$ curl -sS -i $*" | sed "s#$B#http://127.0.0.1:{http_port}#g"; curl -sS -i "$@" 2>&1; echo; } > "$name.txt"
}
step 01-version "$B/version"
step 02-pruneoptions "$B/pruneoptions"
step 03-list-fresh "$B/mail?pageNumber=1"
python3 -I - "$SMTP" > 04-smtp-deliveries.txt <<'P'
import smtplib, sys
port=int(sys.argv[1])
def send(frm,to,subj,body):
    msg=(f"From: {frm}\r\nTo: {to}\r\nSubject: {subj}\r\nMessage-ID: <{subj}@observe.test>\r\n"
         f"Date: Sun, 06 Dec 2026 03:00:00 +0000\r\nX-Observe: header-{subj}\r\nMIME-Version: 1.0\r\n"
         f"Content-Type: text/plain; charset=utf-8\r\n\r\n{body}\r\n")
    s=smtplib.SMTP("127.0.0.1",port,timeout=10); s.sendmail(frm,[to],msg); s.quit()
    print(f"--- delivered to {to}, {len(msg)} octets:"); print(msg, end="")
send("sender@observe.test","alice@observe.test","observe-a1","first for alice\r\nline two")
send("sender@observe.test","alice@observe.test","observe-a2","second for alice")
send("sender@observe.test","bob@observe.test","observe-b1","first for bob")
P
for i in $(seq 1 100); do curl -s "$B/mailcount" | grep -q '"mailCount":3' && break; sleep 0.1; done
step 05-mailcount-before "$B/mailcount"
step 06-list-before "$B/mail?pageNumber=1"
ID=$(curl -s "$B/mail?pageNumber=1" | python3 -I -c 'import json,sys; print([m["id"] for m in json.load(sys.stdin)["mailItems"] if m["subject"]=="observe-a1"][0])')
step 07-get-by-id "$B/mail/$ID"
step 08-get-message "$B/mail/$ID/message"
step 09-get-messageraw "$B/mail/$ID/messageraw"
step 10-delete-all -X DELETE -H 'Content-Type: application/json' --data '{"pruneCode":"all"}' "$B/mail"
step 11-mailcount-after "$B/mailcount"
step 12-list-after "$B/mail?pageNumber=1"
kill -TERM "$PID"; wait "$PID"; echo "server-exit=$?" > 13-server-exit.txt
sed -i "s#$OUT#{out}#g; s#:$HTTP#:{http_port}#g; s#:$SMTP#:{smtp_port}#g; s#:$UI#:{ui_port}#g" server.log
rm -rf run
