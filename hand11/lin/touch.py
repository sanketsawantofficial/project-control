# Real touches through the emulator's own console, so the screen reader hears them:
# touch.py swipe x0 y0 x1 y1 [ms] | tap x y [times]
import socket,sys,time,os
s=socket.create_connection(('127.0.0.1',5554)); s.settimeout(1)
def rd():
    try: return s.recv(4096)
    except Exception: return b''
rd(); tok=open(os.path.expanduser('~/.emulator_console_auth_token')).read().strip()
s.sendall(b'auth '+tok.encode()+b'\n'); rd()
def ev(x,y,b): s.sendall(f'event mouse {int(x)} {int(y)} 0 {b}\n'.encode())
a=sys.argv
if a[1]=='swipe':
    x0,y0,x1,y1=map(int,a[2:6]); ms=int(a[6]) if len(a)>6 else 120; n=8
    ev(x0,y0,1)
    for i in range(1,n+1): time.sleep(ms/1000/n); ev(x0+(x1-x0)*i/n,y0+(y1-y0)*i/n,1)
    ev(x1,y1,0)
else:
    x,y=map(int,a[2:4])
    for i in range(int(a[4]) if len(a)>4 else 1): ev(x,y,1); time.sleep(.05); ev(x,y,0); time.sleep(.1)
time.sleep(.1); print(rd()[-60:])
