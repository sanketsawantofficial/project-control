import sys,struct,grpc
def msg(t,v): 
    d=b''.join(struct.pack('<f',x) for x in v); pv=b'\x0a'+bytes([len(d)])+d
    return (b'\x08'+bytes([t]) if t else b'')+b'\x1a'+bytes([len(pv)])+pv
c=grpc.insecure_channel('127.0.0.1:8554')
f=c.unary_unary('/android.emulation.control.EmulatorController/setPhysicalModel',request_serializer=lambda x:x,response_deserializer=lambda x:x)
a=list(map(float,sys.argv[1:]))
f(msg(0,a[:3]),timeout=10);f(msg(1,a[3:6]),timeout=10);print('pose set')
