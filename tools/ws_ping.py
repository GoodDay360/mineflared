# Probe: Minecraft status ping through a Cloudflare Tunnel over WebSocket, like `cloudflared access tcp`.
import base64, json, os, socket, ssl, struct, sys
host = sys.argv[1]
def varint(n):
    out = b""
    while True:
        b = n & 0x7F; n >>= 7
        out += bytes([b | (0x80 if n else 0)])
        if not n: return out
def packet(data): return varint(len(data)) + data
def mcstr(s): b = s.encode(); return varint(len(b)) + b
s = ssl.create_default_context().wrap_socket(socket.create_connection((host, 443), timeout=10), server_hostname=host)
key = base64.b64encode(os.urandom(16)).decode()
s.sendall((f"GET / HTTP/1.1\r\nHost: {host}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n"
           f"Sec-WebSocket-Key: {key}\r\nSec-WebSocket-Version: 13\r\n\r\n").encode())
head = b""
while b"\r\n\r\n" not in head: head += s.recv(1)
print(head.split(b"\r\n")[0].decode())
def send(payload):
    mask = os.urandom(4); n = len(payload)
    hdr = bytes([0x82]) + (bytes([0x80 | n]) if n < 126 else bytes([0x80 | 126]) + struct.pack(">H", n))
    s.sendall(hdr + mask + bytes(b ^ mask[i % 4] for i, b in enumerate(payload)))
hs = packet(varint(0) + varint(775) + mcstr(host) + struct.pack(">H", 25565) + varint(1))
send(hs + packet(varint(0)))
buf = b""
def recv_frame():
    def rd(n):
        d = b""
        while len(d) < n: d += s.recv(n - len(d))
        return d
    b1, b2 = rd(2); n = b2 & 0x7F
    if n == 126: n = struct.unpack(">H", rd(2))[0]
    elif n == 127: n = struct.unpack(">Q", rd(8))[0]
    return b1 & 0x0F, rd(n)
while len(buf) < 5 or True:
    op, data = recv_frame(); buf += data
    try:
        i = 0; ln = 0; sh = 0
        while True:
            b = buf[i]; ln |= (b & 0x7F) << sh; i += 1; sh += 7
            if not b & 0x80: break
        if len(buf) >= i + ln: break
    except IndexError: pass
body = buf[i:]
j = 1; sl = 0; sh = 0
while True:
    b = body[j]; sl |= (b & 0x7F) << sh; j += 1; sh += 7
    if not b & 0x80: break
st = json.loads(body[j:j+sl])
print("version:", st.get("version")); print("players:", st.get("players", {}).get("online"), "/", st.get("players", {}).get("max"))
print("motd:", json.dumps(st.get("description"))[:120])
