"""QSU combined preview. Run as Termux user, never as root."""
import hashlib, html, os, re, struct, subprocess, tempfile, sys
from pathlib import Path

def validate(data):
    if len(data)<8: raise ValueError("Eksik başlık")
    magic,ver=struct.unpack_from("<II",data)
    if magic!=0x7f4b5355 or ver not in (2,3,4): raise ValueError("Bilinmeyen kayıt biçimi")
    size=784 if ver==4 else 776
    if (len(data)-8)%size: raise ValueError("Eksik kayıt veya farklı ABI")
    ids=set()
    for off in range(8,len(data),size):
        row=data[off:off+size]
        uid,flag=struct.unpack_from("<iB",row,260)
        if uid<0 or uid in ids or flag>1 or b'\0' not in row[4:260]:
            raise ValueError("Geçersiz veya yinelenen profil")
        ids.add(uid)
    return len(ids)

def save(folder,data):
    count=validate(data)
    if not count: raise ValueError("Boş profil listesi, yedek atlandı")
    folder.mkdir(mode=0o700,parents=True,exist_ok=True)
    digest=hashlib.sha256(data).hexdigest()
    dest=folder/(digest+".bin")
    if not dest.exists():
        with tempfile.NamedTemporaryFile(dir=folder,delete=False) as f:
            f.write(data)
            f.flush()
            os.fsync(f.fileno())
        os.replace(f.name,dest)
        fd=os.open(folder,os.O_RDONLY)
        try: os.fsync(fd)
        finally: os.close(fd)
    verify(dest)
    return count

def verify(p):
    data=p.read_bytes()
    if hashlib.sha256(data).hexdigest()!=p.stem: raise ValueError("Özet uyuşmuyor")
    return validate(data)

def idle(data):
    for name,limit in [('policy0',1708800),('policy6',1843200)]:
        rows=re.findall('===== '+name+r' =====\n\d+\n((?:\d+ +\d+\n)+)',data)
        if len(rows)!=2: raise ValueError("İki sayaç gerekli")
        a,b=[dict(tuple(map(int,line.split())) for line in r.splitlines()) for r in rows]
        if a.keys()!=b.keys(): raise ValueError("Frekans tablosu değişti")
        d={k:b[k]-a[k] for k in a}
        if min(d.values())<0 or not sum(d.values()): raise ValueError("Sayaç geçersiz")
        yield f"{name} ≥ {limit/1000:g} MHz · %{100*sum(v for k,v in d.items() if k>=limit)/sum(d.values()):.1f}"
    a,b=[list(map(int,line.split()[:8])) for line in re.findall(r'^cpu +([0-9 ]+)$',data,re.M)]
    d=[y-x for x,y in zip(a,b)]
    if len(d)!=8 or min(d)<0 or not sum(d): raise ValueError("CPU sayacı geçersiz")
    yield f"Ortalama işlemci kullanımı · %{100*(1-(d[3]+d[4])/sum(d)):.1f}"

def config(data):
    for key in ('PSI','MEMCG','MEMCG_SWAP','IKCONFIG_PROC','KSU'):
        yield key+' · '+('etkin' if 'CONFIG_'+key+'=y' in data.splitlines() else 'etkin görünmüyor')

def root(cmd):
    return subprocess.run(['su','-c',cmd],capture_output=True,timeout=30,check=True).stdout

def modules(data):
    seen=set()
    for line in data.splitlines():
        name,state,mid,boot=line.split('|')
        issues=[]
        if not mid or mid!=name: issues.append('kimlik kontrolü gerekli')
        if mid and mid in seen: issues.append('yinelenen kimlik')
        seen.add(mid)
        if state=='aktif' and boot=='1': issues.append('açılış betiği var')
        yield ' · '.join([name,state]+issues)

scan="""for m in /data/adb/modules/*; do
[ -d "$m" ] || continue
s=aktif
[ -f "$m/disable" ] && s=kapalı
[ -f "$m/remove" ] && s=silinecek
b=0
if [ -f "$m/post-fs-data.sh" ] || [ -f "$m/service.sh" ]; then b=1; fi
i=$(sed -n 's/^id=//p' "$m/module.prop" | head -1 | tr -d '\\r')
printf '%s|%s|%s|%s\\n' "${m##*/}" "$s" "$i" "$b"
done
exit 0"""

def main():
    os.umask(0o077)
    home=Path.home()/'.qsu-preview'
    download=Path('/sdcard/Download')
    home.mkdir(mode=0o700,exist_ok=True)
    report=[]
    def add(title,fn):
        try: items=list(fn())
        except Exception as e: items=['Kontrol tamamlanamadı · '+type(e).__name__+' '+(str(e) if isinstance(e,ValueError) else '')]
        report.append((title,items or ['Kayıt yok']))
    def backup():
        cmd='cat /data/adb/ksu/.allowlist'
        data=root(cmd)
        if data!=root(cmd): raise ValueError('Profil listesi değişti')
        yield f'{save(home/"backups",data)} profil yerel olarak yedeklendi'
    add('İzin yedeği',backup)
    add('Yedek denetimi',lambda:(f'{p.stem[:10]} · {verify(p)} profil' for p in sorted((home/'backups').glob('*.bin'))))
    add('Modül işaretleri',lambda:modules(root(scan).decode()))
    add('Qernel · indirilen yapılandırma',lambda:config((download/'Qernel-config.txt').read_text()))
    add('Önceki boşta testi',lambda:idle((download/'Qernel-Idle-Test.txt').read_text()))
    add('Çalışan kernel',lambda:[os.uname().release,root('getenforce').decode().strip()])
    page='<meta charset=utf-8><meta name=viewport content="width=device-width,initial-scale=1"><style>body{background:#101713;color:#edf5ef;font:16px system-ui;max-width:640px;margin:auto;padding:20px}section{background:#1e2b24;border-radius:20px;padding:16px;margin:12px 0}h2{font-size:18px;color:#93ebbb}p{overflow-wrap:anywhere}</style><h1>QSU · Önizleme</h1>'
    for title,items in report:
        print(title,*items,sep='\\n  '.replace('\\n','\n'))
        page+='<section><h2>'+title+'</h2>'+''.join('<p>'+html.escape(i)+'</p>' for i in items)+'</section>'
    (home/'report.html').write_text(page)
    print(home/'report.html')

if __name__=='__main__': main()
