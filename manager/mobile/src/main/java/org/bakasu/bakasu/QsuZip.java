package org.bakasu.bakasu;
import java.util.*;
import java.util.zip.*;
import java.io.*;
public final class QsuZip {
 public static String inspect(InputStream input)throws IOException {
    Set<String> names=new HashSet<>();
    byte[] buf=new byte[8192];long total=0;
    Properties props=new Properties();
    try(ZipInputStream zip=new ZipInputStream(input)){
        ZipEntry entry;
        while((entry=zip.getNextEntry())!=null){
            String n=entry.getName();
            if(n.length()>1024||n.startsWith("/")||n.contains("\\")||Arrays.asList(n.split("/")).contains("..")||!names.add(n)||names.size()>4096)throw new IOException();
            ByteArrayOutputStream meta=n.equals("module.prop")?new ByteArrayOutputStream():null;
            int len;
            while((len=zip.read(buf))!=-1){
                total+=len;
                if(total>134217728L||Thread.currentThread().isInterrupted())throw new IOException();
                if(meta!=null){if(meta.size()+len>65536)throw new IOException();meta.write(buf,0,len);}
            }
            if(meta!=null)props.load(new InputStreamReader(new ByteArrayInputStream(meta.toByteArray()),"UTF-8"));
        }
    }
    String id=props.getProperty("id","");
    if(!id.matches("[a-zA-Z][a-zA-Z0-9._-]{0,127}"))return "Geçerli modül kimliği bulunamadı.";
    StringBuilder out=new StringBuilder(id+" · "+names.size()+" kayıt");
    for(String file:new String[]{"post-fs-data.sh","service.sh","boot-completed.sh","sepolicy.rule","system.prop","customize.sh"})
        if(names.contains(file))out.append("\n").append(file);
    return out.toString();
 }
}