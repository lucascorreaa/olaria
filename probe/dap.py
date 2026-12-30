import json,subprocess,sys,threading,time,os,socket
mode,dbg,dotnet,dll=sys.argv[1:5]
src=os.path.abspath('app/Program.cs')
p=subprocess.Popen([dbg,'--interpreter=vscode'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
seq=0;done=threading.Event();ready=threading.Event();confd=threading.Event()
def send(c,a={}):
    global seq; seq+=1
    b=json.dumps(dict(seq=seq,type='request',command=c,arguments=a)).encode()
    p.stdin.write(b'Content-Length: %d\r\n\r\n'%len(b)+b); p.stdin.flush(); print('>',c,flush=True)
def read():
    while True:
        l=p.stdout.readline()
        if not l: print('EOF',flush=True); return
        if l.lower().startswith(b'content-length'):
            n=int(l.split(b':')[1]); p.stdout.readline(); m=json.loads(p.stdout.read(n))
            if m.get('event') in('capabilities','module','thread') or m.get('command')=='initialize': continue
            print('<',json.dumps({k:m[k] for k in('command','event','success','message','body') if m.get(k) is not None})[:260],flush=True)
            if m.get('event')=='initialized': ready.set()
            if m.get('event')=='stopped': done.set(); send('stackTrace',dict(threadId=m['body']['threadId']))
            if m.get('command')=='configurationDone': confd.set()
        else: print('?',l[:200],flush=True)
threading.Thread(target=read,daemon=True).start()
def bps():
    send('setBreakpoints',dict(source=dict(path=src),breakpoints=[dict(line=4)])); send('configurationDone')
def rq(s,cs,cmd):
    s.sendall(b'DOTNET_IPC_V1\0'+(20).to_bytes(2,'little')+bytes([cs,cmd,0,0])); print('ipc',s.recv(64),flush=True)
send('initialize',dict(clientID='x',adapterID='coreclr',linesStartAt1=True,columnsStartAt1=True,pathFormat='path'))
ready.wait(5); c=None
if mode=='launch-first':
    send('launch',dict(program=dotnet,args=[dll],cwd=os.getcwd(),env={})); time.sleep(.3); bps()
elif mode=='sh':
    open('/tmp/tty','w').close()
    send('launch',dict(name='x',type='coreclr',program='/bin/sh',args=['-c','tty=$1; shift; exec "$@" <"$tty" >"$tty" 2>&1','sh','/tmp/tty',dotnet,dll],cwd=os.getcwd(),env={},justMyCode=True,stopAtEntry=False)); bps()
elif mode=='bps-first':
    bps(); send('launch',dict(program=dotnet,args=[dll],cwd=os.getcwd(),env={}))
elif mode=='attach':
    c=subprocess.Popen([dotnet,dll],stdout=open('out.txt','w')); time.sleep(3); send('attach',dict(processId=c.pid)); time.sleep(.3); bps()
elif mode=='suspend':
    path='/tmp/p.sock'
    if os.path.exists(path): os.unlink(path)
    l=socket.socket(socket.AF_UNIX); l.bind(path); l.listen(9)
    c=subprocess.Popen(['/bin/sh','-c','exec "$@"','sh',dotnet,dll],stdout=open('out.txt','w'),env={**os.environ,'DOTNET_DiagnosticPorts':path+',suspend'})
    s,_=l.accept(); print('greeting',s.recv(34)[:8],'pid',c.pid,flush=True)
    send('attach',dict(processId=c.pid)); time.sleep(.5); bps(); time.sleep(1.5); rq(s,4,1)
print('HIT' if done.wait(15) else 'NO HIT',mode,flush=True); time.sleep(1)
if mode=='sh': print('antes de parar:',repr(open('/tmp/tty').read()[:60]))
if c: print('out:',open('out.txt').read()[:80]); c.kill()
p.kill()
