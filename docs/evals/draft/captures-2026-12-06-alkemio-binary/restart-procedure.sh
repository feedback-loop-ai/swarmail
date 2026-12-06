#!/bin/bash
# alkemio-restart-observe.sh OUT BIN [LOADER]: start a pinned MailSlurper binary on a fresh SQLite store, deliver two
# messages, stop it, start it again on the same config and store file, and record what the store holds each time.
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
B=http://127.0.0.1:$HTTP
start() { ( cd run && exec ${LOADER:+"$LOADER"} "$BIN" ) > "$1" 2>&1 & PID=$!
  for i in $(seq 1 100); do curl -s -o /dev/null "$B/mailcount" && break; sleep 0.1; done; }
step() { local name=$1; shift
  { echo "\$ curl -sS -i $*" | sed "s#$B#http://127.0.0.1:{http_port}#g"; curl -sS -i "$@" 2>&1; echo; } > "$name.txt"; }
store() { { echo "\$ ls data; sha256sum data/*"; ( cd run && ls -1 data && sha256sum data/* 2>&1 ); } > "$1.txt"; }
start server-first.log
step 01-first-mailcount-fresh "$B/mailcount"
python3 -I - "$SMTP" > 02-smtp-deliveries.txt <<'P'
import smtplib, sys
port=int(sys.argv[1])
for subj,to in (("restart-1","alice@observe.test"),("restart-2","bob@observe.test")):
    msg=(f"From: sender@observe.test\r\nTo: {to}\r\nSubject: {subj}\r\nDate: Sun, 06 Dec 2026 03:00:00 +0000\r\n\r\nbody of {subj}\r\n")
    s=smtplib.SMTP("127.0.0.1",port,timeout=10); s.sendmail("sender@observe.test",[to],msg); s.quit()
    print(f"--- delivered to {to}, {len(msg)} octets:"); print(msg, end="")
P
for i in $(seq 1 100); do curl -s "$B/mailcount" | grep -q '"mailCount":2' && break; sleep 0.1; done
step 03-first-mailcount-after-delivery "$B/mailcount"
step 04-first-list "$B/mail?pageNumber=1"
kill -TERM "$PID"; wait "$PID"; echo "server-exit=$?" > 05-first-exit.txt
store 06-store-file-between-runs
start server-second.log
step 07-second-mailcount "$B/mailcount"
step 08-second-list "$B/mail?pageNumber=1"
kill -TERM "$PID"; wait "$PID"; echo "server-exit=$?" > 09-second-exit.txt
store 10-store-file-after-second-run
sed -i "s#$OUT#{out}#g; s#:$HTTP#:{http_port}#g; s#:$SMTP#:{smtp_port}#g; s#:$UI#:{ui_port}#g" server-first.log server-second.log
rm -rf run
