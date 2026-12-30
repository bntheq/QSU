import java.io.*;
import java.util.zip.*;
import org.bakasu.bakasu.QsuZip;
class ZipTest{
 static String scan(String path)throws Exception{
   ByteArrayOutputStream out=new ByteArrayOutputStream();
   try(ZipOutputStream z=new ZipOutputStream(out)){
     z.putNextEntry(new ZipEntry("module.prop"));z.write("id=example".getBytes());
     z.putNextEntry(new ZipEntry(path));
   }
   return QsuZip.inspect(new ByteArrayInputStream(out.toByteArray()));
 }
 public static void main(String[] args)throws Exception{
   if(!scan("service.sh").contains("service.sh"))throw new AssertionError();
   if(!scan("zygisk/x86.so").contains("ARM64"))throw new AssertionError();
   if(scan("zygisk/arm64-v8a.so").contains("ARM64"))throw new AssertionError();
   for(String name:new String[]{"../test","/test","a/../b","a/./b","a//b","C:/file","a\\b"})try{scan(name);throw new AssertionError();}catch(IOException expected){}
 }
}