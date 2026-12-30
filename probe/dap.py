import json,subprocess,sys,threading,time,os
dbg,prog,args=sys.argv[1],sys.argv[2],sys.argv[3:]
p=subprocess.Popen([dbg,'--interpreter=vscode'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
seq=0
def send(c,a):
    global seq; seq+=1
    b=json.dumps(dict(seq=seq,type='request',command=c,arguments=a)).encode()
    p.stdin.write(b'Content-Length: %d\r\n\r\n'%len(b)+b); p.stdin.flush()
def read():
    while True:
        l=p.stdout.readline()
        if not l: print('EOF',flush=True); return
        if l.lower().startswith(b'content-length'):
            n=int(l.split(b':')[1]); p.stdout.readline(); m=json.loads(p.stdout.read(n))
            print('<',json.dumps({k:m.get(k) for k in('type','command','event','success','message','body')})[:300],flush=True)
            if m.get('event')=='initialized': send('setBreakpoints',dict(source=dict(path=os.path.abspath('app/Program.cs')),breakpoints=[dict(line=2)])); send('configurationDone',{})
        else: print('?',l[:200],flush=True)
threading.Thread(target=read,daemon=True).start()
send('initialize',dict(clientID='x',adapterID='coreclr',linesStartAt1=True,columnsStartAt1=True,pathFormat='path'))
time.sleep(1)
send('launch',dict(name='x',type='coreclr',program=prog,args=args,cwd=os.getcwd(),env={},justMyCode=True,stopAtEntry=False))
time.sleep(12); p.kill()
