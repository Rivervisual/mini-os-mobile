#!/bin/sh
set -e

MCP=/root/dockdroid-mcp
chmod +x "$MCP"

echo "=== [1] Start headless DockDroid (Android 13) ==="
chmod 755 /run
mkdir -p /run/dbus /run/user/0 /run/user/0/pulse /run/dockdroid /dev/binderfs /var/lib/dockdroid/root
chmod 700 /run/user/0
touch /run/user/0/pulse/native
ln -sf /dev/binderfs/binder /dev/binder
ln -sf /dev/binderfs/hwbinder /dev/hwbinder
ln -sf /dev/binderfs/vndbinder /dev/vndbinder
chmod 666 /dev/binderfs/binder /dev/binderfs/hwbinder /dev/binderfs/vndbinder 2>/dev/null || true
export XDG_RUNTIME_DIR=/run/user/0 WAYLAND_DISPLAY=wayland-1

weston --backend=headless --renderer=pixman --width=720 --height=1280 --socket=wayland-1 --no-config </dev/null >/tmp/weston.log 2>&1 &
WPID=$!
sleep 1

python3 -c "import socket,os,time; p='/run/dockdroid/ctl'; os.path.exists(p) and os.unlink(p); s=socket.socket(socket.AF_UNIX); s.bind(p); s.listen(1); c,_=s.accept(); time.sleep(120)" </dev/null >/tmp/ctl.log 2>&1 &
CPID=$!
sleep 0.3

cp /var/lib/dockdroid/dockdroid.prop /tmp/dd.prop 2>/dev/null || touch /tmp/dd.prop
/var/lib/dockdroid/dockdroid start \
  --system /var/lib/dockdroid/images/system.img \
  --vendor /var/lib/dockdroid/images/vendor.img \
  --data /var/lib/dockdroid/data \
  --run /run/dockdroid \
  --root /var/lib/dockdroid/root \
  --prop /tmp/dd.prop \
  --wayland-sock /run/user/0/wayland-1 \
  --pulse-sock /run/user/0/pulse/native \
  --init /init \
  --freeze-delay-ms 1500 \
  --strip-lite \
  --net \
  </dev/null >/tmp/dd.log 2>&1 &
DPID=$!

PID=""
i=0
while [ "$i" -lt 45 ]; do
    PID=$(pidof system_server 2>/dev/null | awk '{print $1}' || true)
    if [ -n "$PID" ] && dmesg | grep -q 'processing action (sys.boot_completed=1)'; then
        echo "system_server PID=$PID (boot_completed at ${i}s)"
        break
    fi
    sleep 1
    i=$((i + 1))
done

if [ -z "$PID" ]; then
    echo "WARN: system_server belum jalan; fallback ke PID 1"
    PID=1
fi

echo "=== [2] JSON-RPC session against PID=$PID ==="
cat <<EOF | "$MCP" > /tmp/mcp_out.jsonl
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"test","version":"0.1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"memory_summary","arguments":{}}}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"list_apps","arguments":{"filter":"system_server"}}}
{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"list_maps","arguments":{"pid":$PID,"scannable_only":true,"limit":8}}}
{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"freeze","arguments":{}}}
{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"scan_value","arguments":{"pid":$PID,"kind":"i32","value":1000,"max_hits":10}}}
{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"narrow_scan","arguments":{"kind":"i32","value":1000}}}
{"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"thaw","arguments":{}}}
EOF

echo "=== [3] MCP RAW OUTPUT ==="
cat /tmp/mcp_out.jsonl

echo "=== [4] EXTRACT HIT FROM id:7 & TEST read_mem ==="
HIT=$(grep '"id":7' /tmp/mcp_out.jsonl | grep -o '0x[0-9a-f]\+' | head -n 1 || true)
if [ -n "$HIT" ]; then
    echo "read_mem pid=$PID addr=$HIT"
    echo "{\"jsonrpc\":\"2.0\",\"id\":10,\"method\":\"tools/call\",\"params\":{\"name\":\"read_mem\",\"arguments\":{\"pid\":$PID,\"addr\":\"$HIT\",\"len\":32}}}" | "$MCP"
else
    echo "SKIP: tidak ada hit alamat untuk read_mem"
fi

echo "=== [5] CLEANUP ==="
kill "$DPID" "$CPID" "$WPID" 2>/dev/null || true
echo "DONE=1"
