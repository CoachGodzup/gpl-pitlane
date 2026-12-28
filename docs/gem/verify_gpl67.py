import glob,re,os,pefile
B='binaries/extracted-1.08/'
g=pefile.PE(B+'gplc67.exe');o=pefile.PE(B+'gpl.exe')
def show(p,n):
    print(n);[print('  ',s.Name.rstrip(b'\0').decode(),hex(0x400000+s.VirtualAddress),'vs',hex(s.Misc_VirtualSize),'raw',hex(s.SizeOfRawData)) for s in p.sections]
show(o,'gpl.exe');show(g,'gplc67.exe')
def img(p):
    m=bytearray(p.OPTIONAL_HEADER.SizeOfImage)
    for s in p.sections:
        d=s.get_data()[:s.Misc_VirtualSize or None]; m[s.VirtualAddress:s.VirtualAddress+len(d)]=d
    return m
G=img(g);O=img(o); final={}
for f in sorted(glob.glob('gem/patch-xml/gpl67/*.xml')):
    t=re.sub(r'(?s)<!--.*?-->','',open(f,errors='replace').read());tags=set(re.findall(r'<([A-Za-z]+)',t));n=ok=ok8=0
    for x in re.findall(r'(?s)<BinaryPatch>(.*?)</BinaryPatch>',t):
        a=int(re.search(r'<VirtualAddress>\s*(\w+)',x)[1],16);d=bytes.fromhex(re.sub(r'\s','',re.search(r'(?s)<Data>(.*?)</Data>',x)[1]));n+=1
        a2=a+8 if 0x54C5B8<=a<=0x971FFF else a
        if G[a2-0x400000:a2-0x400000+len(d)]==d: ok+=1
        for i,b in enumerate(d): final[a2+i]=(b,f[-6:-4])
    print(f[-6:],'patch',n,'presenti',ok,'altri tag',tags-{'GPLPatch','ExeSection','Name','MinimumFileSize','MinimumVirtualSize','BinaryPatch','VirtualAddress','Data'})
import struct,collections,itertools
rd=lambda m,a:struct.unpack_from('<I',m,a-0x400000)[0]
fix=lambda a:a
def run(order,base):
    M=bytearray(G[:0]);M=bytearray(len(G));M[:len(O)]=O
    for q in order:
        t=re.sub(r'(?s)<!--.*?-->','',open(f'gem/patch-xml/gpl67/{q}.xml',errors='replace').read())
        for x in re.findall(r'(?s)<BinaryPatch>(.*?)</BinaryPatch>',t):
            a=fix(int(re.search(r'<VirtualAddress>\s*(\w+)',x)[1],16))-0x400000;d=bytes.fromhex(re.sub(r'\s','',re.search(r'(?s)<Data>(.*?)</Data>',x)[1]));M[a:a+len(d)]=d
        for x in re.findall(r'(?s)<Relocation>(.*?)</Relocation>',t):
            T=re.search(r'<Type>\s*(\w+)',x)[1];fr=int(re.search(r'<FromVirtualAddress>\s*(\w+)',x)[1],16);to=int(re.search(r'<ToVirtualAddress>\s*(\w+)',x)[1],16)
            f=fix(fr);to=fix(to);old=rd(M,f) if base else 0
            v=(to-(f+4) if T=='0x0014' else to)
            struct.pack_into('<I',M,f-0x400000,(v+old)&0xffffffff)
    d=[i for i in range(0x1000,len(G)) if G[i]!=M[i]]
    nr=[i for i in d if not 0x572000<=i<0x57d000]
    return len(d),len(nr),nr
allp=[os.path.basename(f)[:2] for f in sorted(glob.glob('gem/patch-xml/gpl67/*.xml'))]
for base in (0,1):
    a,b,nr=run(allp,base);print('addendo',base,'diversi',a,'fuori da .rsrc',b)
base=0 if run(allp,0)[1]<=run(allp,1)[1] else 1
full=run(allp,base)[1]
for q in allp: print('senza',q,run([p for p in allp if p!=q],base)[1],end='; ')
nr=run(allp,base)[2];z=[]
for i in nr:
    a=i+0x400000
    if z and a-z[-1][1]<=16:z[-1][1]=a
    else:z.append([a,a])
print('\nzone residue',len(z),[(hex(a),b-a+1) for a,b in z[:40]])
