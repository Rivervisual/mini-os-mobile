import socket,sys,time,uuid
def run(cmd,timeout=60):
    s=socket.create_connection(("172.16.42.1",2323),timeout=8); s.settimeout(2)
    time.sleep(0.4)
    try: s.recv(65536)
    except OSError: pass
    mark=uuid.uuid4().hex[:8]
    s.sendall(f"sh {cmd}\nsh echo __$((1))_{mark}\n".encode())
    out=b""; end=time.time()+timeout
    while time.time()<end and f"__1_{mark}".encode() not in out:
        try:
            d=s.recv(65536)
            if not d: break
            out+=d
        except socket.timeout: pass
    s.close()
    return out.decode("utf-8","replace").split(f"__1_{mark}")[0]
if __name__=="__main__": print(run(sys.argv[1]))
