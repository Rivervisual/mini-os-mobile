#!/usr/bin/env python3
"""Security benchmark 1 perintah (read-only) untuk Mini OS + DockDroid.

Profil: External-Hardened, Owner-Sovereign (aman dari serangan luar/jaringan/APK,
tetap memberi akses penuh ke pemilik fisik/root untuk debug & inspeksi RAM container).
Mengikuti pola koneksi USB RNDIS yang sama dengan device_health_check.py.
"""

import argparse
import json
import re
import socket
import sys


def sh(host: str, port: int, cmd: str, timeout: int = 15) -> str:
    s = socket.create_connection((host, port), timeout=timeout)
    s.settimeout(timeout)
    s.sendall((cmd.rstrip("\n") + "\nexit\n").encode())
    s.shutdown(socket.SHUT_WR)
    chunks = []
    while True:
        try:
            d = s.recv(65536)
            if not d:
                break
            chunks.append(d)
        except (socket.timeout, ConnectionResetError):
            break
    s.close()
    return b"".join(chunks).decode("utf-8", errors="replace")


def parse_sections(raw: str) -> dict[str, list[str]]:
    sections: dict[str, list[str]] = {}
    cur = None
    for line in raw.splitlines():
        m = re.match(r"^@@([A-Z0-9_]+)@@$", line.strip())
        if m:
            cur = m.group(1)
            sections[cur] = []
        elif cur is not None:
            s = line.strip()
            if s:
                sections[cur].append(s)
    return sections


def main() -> int:
    ap = argparse.ArgumentParser(
        description="Read-only security benchmark untuk Mini OS + DockDroid via USB RNDIS"
    )
    ap.add_argument("--host", default="192.168.7.2", help="IP target HP (default: 192.168.7.2)")
    ap.add_argument("--port", type=int, default=23, help="Port nc root shell (default: 23)")
    ap.add_argument("--json", dest="json_out", default=None, help="Simpan hasil ke file JSON")
    args = ap.parse_args()

    probe = r"""
echo '@@SYSCTL@@'
for k in \
  kernel.randomize_va_space \
  kernel.kptr_restrict \
  kernel.dmesg_restrict \
  kernel.unprivileged_bpf_disabled \
  fs.protected_symlinks \
  fs.protected_hardlinks \
  net.ipv4.conf.all.rp_filter; do
  p="/proc/sys/$(echo "$k" | tr '.' '/')"
  if [ -r "$p" ]; then
    echo "$k=$(cat "$p" 2>/dev/null)"
  else
    echo "$k=MISSING"
  fi
done
echo '@@KCONFIG@@'
if [ -r /proc/config.gz ]; then
  zcat /proc/config.gz 2>/dev/null | grep -E '^(CONFIG_STRICT_KERNEL_RWX|CONFIG_RANDOMIZE_BASE|CONFIG_ARM64_PAN|CONFIG_STACKPROTECTOR|CONFIG_CC_STACKPROTECTOR|CONFIG_CC_STACKPROTECTOR_STRONG|CONFIG_STACKPROTECTOR_STRONG|CONFIG_SECCOMP)=' || true
else
  echo 'NO_CONFIG_GZ'
fi
echo '@@MOUNTS@@'
cat /proc/mounts 2>/dev/null | grep -E ' (/tmp|/run|/dev/shm) ' || true
echo '@@SOCKPERMS@@'
for f in /run/dockdroid/ctl /run/dockdroid/notif.sock /etc/device.toml; do
  if [ -e "$f" ]; then
    ls -ld "$f" 2>/dev/null
  else
    echo "MISSING $f"
  fi
done
echo '@@SUID@@'
find /bin /sbin /usr/bin /usr/sbin -xdev \( -perm -4000 -o -perm -2000 \) 2>/dev/null | head -n 50 || true
echo '@@TCP_LISTEN@@'
awk 'NR>1 && $4=="0A" {print $2}' /proc/net/tcp 2>/dev/null || true
echo '@@GUEST_NS@@'
GPID="$(cat /run/dockdroid/guest.pid 2>/dev/null || true)"
if [ -n "$GPID" ] && [ -d "/proc/$GPID/ns" ]; then
  for ns in pid mnt uts ipc net; do
    p1="$(readlink /proc/1/ns/$ns 2>/dev/null || echo na)"
    pg="$(readlink /proc/$GPID/ns/$ns 2>/dev/null || echo na)"
    echo "$ns:$p1:$pg"
  done
else
  echo 'NO_GUEST_PID'
fi
"""

    raw = sh(args.host, args.port, probe)
    sec = parse_sections(raw)

    results: list[dict[str, str]] = []

    def record(category: str, name: str, status: str, detail: str) -> None:
        results.append(
            {"category": category, "name": name, "status": status, "detail": detail}
        )

    # 1. Sysctl hardening
    sysctl_map = {}
    for line in sec.get("SYSCTL", []):
        if "=" in line:
            k, v = line.split("=", 1)
            sysctl_map[k.strip()] = v.strip()

    # Owner-Sovereign: fokus pada anti-exploit jarak jauh & isolasi non-root.
    # kptr_restrict & dmesg_restrict bersifat opsional (PASS/INFO) agar pemilik fisik tetap leluasa.
    sysctl_rules = [
        ("kernel.randomize_va_space", "2", "FAIL"),
        ("kernel.unprivileged_bpf_disabled", "1", "WARN"),
        ("fs.protected_symlinks", "1", "WARN"),
        ("fs.protected_hardlinks", "1", "WARN"),
        ("net.ipv4.conf.all.rp_filter", "1", "WARN"),
    ]
    for key, expected, fail_level in sysctl_rules:
        val = sysctl_map.get(key, "MISSING")
        if val == "MISSING":
            record("sysctl", key, "WARN", "tidak tersedia di kernel")
        elif val == expected:
            record("sysctl", key, "PASS", f"={val}")
        else:
            record("sysctl", key, fail_level, f"={val} (harapan: {expected})")

    for key in ("kernel.kptr_restrict", "kernel.dmesg_restrict"):
        val = sysctl_map.get(key, "MISSING")
        record("owner", key, "PASS", f"={val} (terbuka untuk pemilik fisik)")

    # 2. Kernel config (if /proc/config.gz exists)
    kcfg_lines = sec.get("KCONFIG", [])
    if kcfg_lines == ["NO_CONFIG_GZ"] or not kcfg_lines:
        record("kernel", "proc-config", "WARN", "/proc/config.gz tidak tersedia")
    else:
        kcfg = dict(line.split("=", 1) for line in kcfg_lines if "=" in line)
        for flag in [
            "CONFIG_STRICT_KERNEL_RWX",
            "CONFIG_RANDOMIZE_BASE",
            "CONFIG_ARM64_PAN",
            "CONFIG_SECCOMP",
        ]:
            val = kcfg.get(flag)
            if val == "y":
                record("kernel", flag, "PASS", "enabled")
            else:
                record("kernel", flag, "WARN", f"{val or 'not set'}")

        if kcfg.get("CONFIG_STACKPROTECTOR_STRONG") == "y" or kcfg.get("CONFIG_CC_STACKPROTECTOR_STRONG") == "y":
            record("kernel", "STACKPROTECTOR", "PASS", "STRONG enabled")
        elif kcfg.get("CONFIG_STACKPROTECTOR") == "y" or kcfg.get("CONFIG_CC_STACKPROTECTOR") == "y":
            record("kernel", "STACKPROTECTOR", "PASS", "enabled")
        else:
            record("kernel", "STACKPROTECTOR", "WARN", "not set")

    # 3. Mount flags (/tmp, /run, /dev/shm)
    mounts = sec.get("MOUNTS", [])
    if not mounts:
        record("mount", "tmpfs-flags", "WARN", "tidak ada mount /tmp|/run|/dev/shm ditemukan")
    else:
        for line in mounts:
            parts = line.split()
            if len(parts) < 4:
                continue
            target, opts = parts[1], parts[3].split(",")
            missing = [f for f in ("nosuid", "nodev") if f not in opts]
            if not missing:
                record("mount", target, "PASS", parts[3])
            else:
                record("mount", target, "WARN", f"kurang {','.join(missing)} ({parts[3]})")

    # 4. DockDroid socket & device.toml permissions
    for line in sec.get("SOCKPERMS", []):
        if line.startswith("MISSING "):
            record("perms", line.split(" ", 1)[1], "WARN", "file tidak ditemukan")
            continue
        parts = line.split()
        mode, path = parts[0], parts[-1]
        if len(mode) >= 10 and mode[8] == "w":
            record("perms", path, "FAIL", f"world-writable ({mode})")
        elif path.endswith((".sock", "/ctl")) and len(mode) >= 10 and mode[7] == "r":
            record("perms", path, "WARN", f"world-readable socket ({mode})")
        else:
            record("perms", path, "PASS", mode)

    # 5. SUID/SGID binaries
    suid = sec.get("SUID", [])
    if not suid:
        record("surface", "suid-sgid", "PASS", "0 file ditemukan")
    else:
        record("surface", "suid-sgid", "WARN", f"{len(suid)} file (contoh: {suid[0]})")

    # 6. Listening TCP ports (hex local_address:port)
    ports = []
    for entry in sec.get("TCP_LISTEN", []):
        if ":" in entry:
            hex_port = entry.split(":", 1)[1]
            try:
                ports.append(int(hex_port, 16))
            except ValueError:
                pass
    ports = sorted(set(ports))
    if 23 in ports:
        record("network", "tcp-listen", "WARN", f"port aktif {ports} (telnet :23 aktif untuk dev)")
    elif ports:
        record("network", "tcp-listen", "PASS", f"port aktif {ports}")
    else:
        record("network", "tcp-listen", "PASS", "tidak ada TCP listen")

    # 7. Guest namespace isolation
    ns_lines = sec.get("GUEST_NS", [])
    if ns_lines == ["NO_GUEST_PID"] or not ns_lines:
        record("container", "namespaces", "WARN", "guest.pid tidak aktif / tidak terbaca")
    else:
        for line in ns_lines:
            parts = line.split(":")
            if len(parts) != 3:
                continue
            ns, p1, pg = parts
            if p1 == "na" or pg == "na":
                record("container", f"ns-{ns}", "WARN", "tidak terbaca")
            elif p1 != pg:
                record("container", f"ns-{ns}", "PASS", "terisolasi dari host")
            else:
                level = "FAIL" if ns in ("pid", "mnt") else "WARN"
                record("container", f"ns-{ns}", level, "sama dengan host PID 1")

    # Summary & output
    counts = {"PASS": 0, "WARN": 0, "FAIL": 0}
    for r in results:
        counts[r["status"]] = counts.get(r["status"], 0) + 1

    print(f"=== Mini OS Security Benchmark [Owner-Sovereign] ({args.host}:{args.port}) ===")
    for r in results:
        print(f"  [{r['status']:4s}] {r['category']:9s} {r['name']:<32s} {r['detail']}")
    total = len(results)
    print(
        f"=== Score: {counts['PASS']}/{total} PASS | "
        f"{counts['WARN']} WARN | {counts['FAIL']} FAIL ==="
    )

    if args.json_out:
        payload = {
            "host": args.host,
            "port": args.port,
            "summary": counts,
            "total": total,
            "results": results,
        }
        with open(args.json_out, "w", encoding="utf-8") as fh:
            json.dump(payload, fh, indent=2)
        print(f"JSON report saved to: {args.json_out}")

    return 1 if counts["FAIL"] > 0 else 0


if __name__ == "__main__":
    raise SystemExit(main())
