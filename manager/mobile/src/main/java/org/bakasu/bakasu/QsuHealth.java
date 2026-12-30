package org.bakasu.bakasu;
import android.app.*;
import android.os.*;
import android.widget.*;
import android.content.Intent;
import android.graphics.Color;
import java.util.*;
import java.util.zip.*;
import java.io.*;

public final class QsuHealth extends Activity {
    private TextView result;
    private final java.util.concurrent.ExecutorService worker=java.util.concurrent.Executors.newSingleThreadExecutor();
    private int dp(int v){return Math.round(getResources().getDisplayMetrics().density*v);}
    private TextView line(LinearLayout col,String msg,int size){
        TextView t=new TextView(this);
        t.setText(msg);t.setTextSize(size);t.setTextColor(Color.rgb(223,243,231));
        t.setPadding(0,dp(12),0,dp(12));col.addView(t);return t;
    }
    @Override public void onCreate(Bundle b){
        super.onCreate(b);
        ScrollView scroll=new ScrollView(this);
        LinearLayout c=new LinearLayout(this);c.setOrientation(LinearLayout.VERTICAL);
        c.setPadding(dp(22),dp(48),dp(22),dp(36));scroll.setBackgroundColor(Color.rgb(15,26,22));
        scroll.addView(c);setContentView(scroll);
        line(c,"QSU Denetim",30);
        ActivityManager.MemoryInfo mi=new ActivityManager.MemoryInfo();
        ((ActivityManager)getSystemService(ACTIVITY_SERVICE)).getMemoryInfo(mi);
        line(c,Build.MODEL+" · Android "+Build.VERSION.RELEASE+"\n"+System.getProperty("os.version")+"\nKullanılabilir RAM  "+(mi.availMem>>20)+" MiB",16);
        line(c,"Modül ön kontrolü",22);
        line(c,"ZIP içeriği çalıştırılmaz. Bu kontrol dosya yapısını inceler, uyumluluk veya güvenlik garantisi vermez.",15);
        Button btn=new Button(this);btn.setText("Modül ZIP’ini incele");c.addView(btn);
        btn.setOnClickListener(v->startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).setType("*/*").addCategory(Intent.CATEGORY_OPENABLE),12));
        result=line(c,"",16);result.setTextIsSelectable(true);
    }
    @Override protected void onActivityResult(int req,int code,Intent intent){
        super.onActivityResult(req,code,intent);
        if(req!=12||code!=RESULT_OK||intent==null||intent.getData()==null)return;
        result.setText("İnceleniyor…");
        worker.execute(()->{
            String output;
            try(InputStream in=getContentResolver().openInputStream(intent.getData())){
                if(in==null)throw new IOException();
                output=QsuZip.inspect(in);
            }catch(Exception e){output="Okunamadı veya sınır aşıldı. Kurulum yapılmadı.";}
            final String msg=output;
            runOnUiThread(()->{if(!isDestroyed())result.setText(msg);});
        });
    }
    @Override protected void onDestroy(){worker.shutdownNow();super.onDestroy();}
}
