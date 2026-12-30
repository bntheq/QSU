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
    let tmp=dir.join(format!(".qsu-boot-{}",id));
    let mut f=fs::OpenOptions::new().create_new(true).write(true).mode(0o600).open(&tmp)?;
    writeln!(f,"{id} {n}")?;
    f.sync_all()?;
    fs::rename(tmp,path)?;
    fs::File::open(dir)?.sync_all()?;
    Ok(n>=3)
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
    complete(&d).unwrap();
    assert!(!begin(&d,&format!("{:036}",4)).unwrap());
    complete(&d).unwrap();
    fs::remove_dir(d).unwrap();
}
