use std::{fs,io,path::Path,os::unix::fs::OpenOptionsExt,io::Write};

pub fn begin(dir:&Path,id:&str)->io::Result<bool>{
    if id.len()!=36 || !id.bytes().all(|b| b.is_ascii_hexdigit() || b==b'-'){
        return Err(io::Error::new(io::ErrorKind::InvalidData,"boot id"));
    }
    let path=dir.join(".qsu-boot");
    let prev=match fs::read_to_string(&path){
        Ok(s)=>s,
        Err(e) if e.kind()==io::ErrorKind::NotFound=>String::new(),
        Err(e)=>return Err(e),
    };
    let mut n=1u8;
    if let Some((last,count))=prev.trim().split_once(' '){
        let prior=count.parse::<u8>().unwrap_or(0);
        n=if last==id {prior} else {prior.saturating_add(1)};
    }
    let tmp=dir.join(format!(".qsu-boot-{}-{}",id,std::process::id()));
    if tmp.exists() { fs::remove_file(&tmp)?; }
    let mut f=fs::OpenOptions::new().create_new(true).write(true).mode(0o600).open(&tmp)?;
    writeln!(f,"{id} {n}")?;
    f.sync_all()?;
    fs::rename(tmp,path)?;
    fs::File::open(dir)?.sync_all()?;
    Ok(n>=3)
}
pub fn recovering(dir:&Path,id:&str)->bool {
    let record=fs::read_to_string(dir.join(".qsu-boot")).unwrap_or_default();
    record.trim().split_once(' ').is_some_and(|(key,n)|key==id && n.parse::<u8>().unwrap_or(0)>=3)
}
pub fn current_recovery(dir:&Path)->bool {
    fs::read_to_string("/proc/sys/kernel/random/boot_id").is_ok_and(|s|recovering(dir,s.trim()))
}
pub fn complete(dir:&Path)->io::Result<()>{
    match fs::remove_file(dir.join(".qsu-boot")){
        Ok(())=>fs::File::open(dir)?.sync_all(),
        Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(()),
        Err(e)=>Err(e),
    }
}
#[test]
fn recovery(){
    let d=std::env::temp_dir().join(format!("qsu-test-{}",std::process::id()));
    fs::create_dir(&d).unwrap();
    for (i,expected) in [(1,false),(1,false),(2,false),(3,true)] {
        assert_eq!(begin(&d,&format!("{i:036}")).unwrap(),expected);
    }
    assert!(recovering(&d,&format!("{:036}",3)));
    assert!(!recovering(&d,&format!("{:036}",2)));
    complete(&d).unwrap();
    assert!(!recovering(&d,&format!("{:036}",3)));
    assert!(!begin(&d,&format!("{:036}",4)).unwrap());
    complete(&d).unwrap();
    fs::remove_dir(d).unwrap();
}

fn invalid()->io::Error { io::Error::new(io::ErrorKind::InvalidData,"QSU profile format") }
fn checked(data:&[u8])->io::Result<()> {
    if data.len()<8 || data[..4]!=0x7f4b5355u32.to_le_bytes() {return Err(invalid())}
    let size=match u32::from_le_bytes(data[4..8].try_into().unwrap()){2|3=>776,4=>784,_=>return Err(invalid())};
    let rows=&data[8..];
    if rows.len()%size!=0 || rows.len()/size>65535 {return Err(invalid())}
    let mut ids=std::collections::HashSet::new();
    for r in rows.chunks_exact(size) {
        if !r[4..260].contains(&0) || r[264]>1 || !ids.insert(&r[260..264]) {return Err(invalid())}
    }
    Ok(())
}
// Keep two generations. Never restore privileges from an old UID automatically.
pub fn snapshot(dir:&Path)->io::Result<()> {
    let src=dir.join(".allowlist");
    let read=|| ->io::Result<Vec<u8>>{
        use std::io::Read;
        let mut buf=Vec::new();
        fs::File::open(&src)?.take(784*65535+9).read_to_end(&mut buf)?;
        checked(&buf)?;
        Ok(buf)
    };
    let data=read()?;
    let last=dir.join(".qsu-last");
    if fs::read(&last).is_ok_and(|old|old==data) {return Ok(())}
    if data!=read()? {return Err(invalid())}
    let tmp=dir.join(format!(".qsu-next-{}",std::process::id()));
    if tmp.exists(){fs::remove_file(&tmp)?;}
    let mut f=fs::OpenOptions::new().create_new(true).write(true).mode(0o600).open(&tmp)?;
    let result=(||->io::Result<()>{
        f.write_all(&data)?;
        f.sync_all()?;
        if last.exists() && checked(&fs::read(&last)?).is_ok(){
            let prior=dir.join(format!(".qsu-prior-{}",std::process::id()));
            if prior.exists(){fs::remove_file(&prior)?;}
            fs::hard_link(&last,&prior)?;
            fs::rename(&prior,dir.join(".qsu-previous"))?;
            if prior.exists(){fs::remove_file(prior)?;}
            fs::File::open(dir)?.sync_all()?;
        }
        fs::rename(&tmp,last)?;
        fs::File::open(dir)?.sync_all()
    })();
    if result.is_err(){let _=fs::remove_file(tmp);}
    result
}
#[test]
fn profile_snapshots(){
    let d=std::env::temp_dir().join(format!("qsu-snap-{}",std::process::id()));
    fs::create_dir(&d).unwrap();
    let mut a=vec![0u8;792];
    a[..4].copy_from_slice(&0x7f4b5355u32.to_le_bytes());
    a[4]=4;
    let src=d.join(".allowlist");
    fs::write(&src,&a).unwrap();
    snapshot(&d).unwrap();
    fs::write(&src,&a[..791]).unwrap();
    assert!(snapshot(&d).is_err());
    assert_eq!(fs::read(d.join(".qsu-last")).unwrap(),a);
    fs::write(&src,&a[..8]).unwrap();
    snapshot(&d).unwrap();
    assert_eq!(fs::read(d.join(".qsu-previous")).unwrap(),a);
    assert_eq!(fs::read(d.join(".qsu-last")).unwrap(),&a[..8]);
    fs::remove_dir_all(d).unwrap();
}

#[test]
fn invalid_profiles(){
    for version in [2u8,3,4]{
        let mut data=vec![0u8;if version==4{792}else{784}];
        data[..4].copy_from_slice(&0x7f4b5355u32.to_le_bytes());
        data[4]=version;
        assert!(checked(&data).is_ok());
        let mut bad=data.clone();
        bad[272]=2;
        assert!(checked(&bad).is_err());
        bad=data.clone();
        bad[12..268].fill(1);
        assert!(checked(&bad).is_err());
        bad=data.clone();
        bad.extend_from_slice(&data[8..]);
        assert!(checked(&bad).is_err());
        data[4]=5;
        assert!(checked(&data).is_err());
    }
}
#[test]
fn interrupted_rotation_keeps_last(){
    let d=std::env::temp_dir().join(format!("qsu-rotate-{}",std::process::id()));
    fs::create_dir(&d).unwrap();
    let mut a=vec![0u8;792];
    a[..4].copy_from_slice(&0x7f4b5355u32.to_le_bytes());
    a[4]=4;
    fs::write(d.join(".allowlist"),&a).unwrap();
    snapshot(&d).unwrap();
    fs::create_dir(d.join(".qsu-previous")).unwrap();
    fs::write(d.join(".allowlist"),&a[..8]).unwrap();
    assert!(snapshot(&d).is_err());
    assert_eq!(fs::read(d.join(".qsu-last")).unwrap(),a);
    fs::remove_dir(d.join(".qsu-previous")).unwrap();
    snapshot(&d).unwrap();
    assert_eq!(fs::read(d.join(".qsu-previous")).unwrap(),a);
    fs::remove_dir_all(d).unwrap();
}
#[test]
fn boot_marker_errors(){
    let d=std::env::temp_dir().join(format!("qsu-marker-{}",std::process::id()));
    fs::create_dir(&d).unwrap();
    assert!(begin(&d,"../bad").is_err());
    fs::write(d.join(".qsu-boot"),b"truncated").unwrap();
    assert!(!begin(&d,&format!("{:036}",1)).unwrap());
    complete(&d).unwrap();
    complete(&d).unwrap();
    fs::remove_dir(d).unwrap();
}