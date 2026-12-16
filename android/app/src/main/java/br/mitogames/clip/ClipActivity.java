package br.mitogames.clip;

import android.app.*;
import android.content.*;
import android.graphics.Bitmap;
import android.media.*;
import android.net.Uri;
import android.os.*;
import android.provider.MediaStore;
import android.view.WindowManager;
import android.webkit.MimeTypeMap;
import android.widget.*;
import com.chaquo.python.Python;
import com.chaquo.python.android.AndroidPlatform;
import org.json.*;
import java.io.*;
import java.nio.file.Files;
import java.util.*;
import java.util.concurrent.*;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.regex.*;

public class ClipActivity extends NativeActivity {
    private final ExecutorService work=Executors.newSingleThreadExecutor();
    private final AtomicBoolean cancel=new AtomicBoolean(false);
    private volatile String link="",status="Pronto para baixar";
    private volatile boolean busy=false;
    private volatile double fraction=0;
    private volatile long revision=0;
    private volatile JSONArray rows=new JSONArray();
    private File mediaDir, thumbDir;
    private Dialog playerDialog;
    private MediaPlayer audioPlayer;
    private final Handler handler=new Handler(Looper.getMainLooper());
    @Override public void onCreate(Bundle state){
        mediaDir=new File(getFilesDir(),"media");mediaDir.mkdirs();
        thumbDir=new File(getCacheDir(),"thumbnails");thumbDir.mkdirs();
        acceptShare(getIntent());
        super.onCreate(state);
        work.execute(this::refresh);
    }
    @Override protected void onNewIntent(Intent intent){super.onNewIntent(intent);setIntent(intent);acceptShare(intent);}
    private void acceptShare(Intent intent){if(intent!=null&&Intent.ACTION_SEND.equals(intent.getAction())){String raw=intent.getStringExtra(Intent.EXTRA_TEXT);if(raw!=null){Matcher m=Pattern.compile("https?://[^\\s<>]+",Pattern.CASE_INSENSITIVE).matcher(raw);if(m.find())link=m.group();}}}
    public String bridge(String command,String arg){
        try{
            switch(command){
                case "snapshot":return new JSONObject().put("link",link).put("status",status).put("busy",busy).put("progress",fraction).put("revision",revision).put("items",rows).toString();
                case "edit":runOnUiThread(this::editLink);break;
                case "start":start(arg);break;
                case "cancel":cancel.set(true);status="Cancelando…";break;
                case "refresh":if(!busy)work.execute(this::refresh);break;
                case "play":case "preview":{File f=checked(arg);runOnUiThread(()->play(f,command.equals("preview")));break;}
                case "export":{File f=checked(arg);work.execute(()->export(f));break;}
                case "delete":{File f=checked(arg);runOnUiThread(()->new AlertDialog.Builder(this).setTitle("Excluir mídia?").setMessage(f.getName()).setNegativeButton("Cancelar",null).setPositiveButton("Excluir",(d,w)->work.execute(()->{status=f.delete()?"Arquivo excluído":"Não foi possível excluir";refresh();})).show());break;}
            }
        }catch(Exception e){status="Erro: "+e.getMessage();}
        return "";
    }
    private void editLink(){
        EditText field=new EditText(this);field.setSingleLine(true);field.setInputType(android.text.InputType.TYPE_CLASS_TEXT|android.text.InputType.TYPE_TEXT_VARIATION_URI);field.setText(link);
        AlertDialog dlg=new AlertDialog.Builder(this).setTitle("Link da mídia").setView(field).setNeutralButton("Colar",null).setNegativeButton("Cancelar",null).setPositiveButton("Confirmar",(d,w)->{link=field.getText().toString().trim();status="Link atualizado";}).create();
        dlg.setOnShowListener(d->{dlg.getButton(AlertDialog.BUTTON_NEUTRAL).setOnClickListener(v->{ClipboardManager cm=(ClipboardManager)getSystemService(CLIPBOARD_SERVICE);if(cm.hasPrimaryClip()){CharSequence txt=cm.getPrimaryClip().getItemAt(0).coerceToText(this);field.setText(txt);}});});
        dlg.getWindow();field.requestFocus();dlg.show();dlg.getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE);
    }
    private synchronized void start(String arg)throws JSONException{
        if(busy)return;JSONObject req=new JSONObject(arg);String url=req.getString("url");boolean audio=req.getBoolean("audio");int height=req.getInt("height");cancel.set(false);busy=true;fraction=0;status="Consultando fonte…";
        work.execute(()->{
            try{if(!Python.isStarted())Python.start(new AndroidPlatform(getApplicationContext()));
                Python.getInstance().getModule("engine").callAttr("download",url,mediaDir.getAbsolutePath(),audio,height,new Progress());
                status="Download concluído. Veja a biblioteca.";fraction=1;
            }catch(Exception e){status=cancel.get()?"Download cancelado":"Falha: "+String.valueOf(e.getMessage());}
            finally{refresh();busy=false;}
        });
    }
    public class Progress { public boolean cancelled(){return cancel.get();} public void progress(double value,String state){fraction=value;if(!cancel.get())status=state.equals("finished")?"Finalizando…":"Baixando mídia…";} }
    private File checked(String value)throws IOException{File f=new File(value).getCanonicalFile();if(!mediaDir.getCanonicalFile().equals(f.getParentFile())||!f.isFile())throw new IOException("Arquivo indisponível");return f;}
    private static String ext(File f){String n=f.getName();int p=n.lastIndexOf('.');return p<0?"":n.substring(p+1).toLowerCase(Locale.ROOT);}
    private static boolean isAudio(File f){return Arrays.asList("mp3","m4a","aac","wav","flac","ogg","opus","weba","alac","mka").contains(ext(f));}
    private static boolean isMedia(File f){return isAudio(f)||Arrays.asList("mp4","webm","mkv","mov","avi","flv","3gp","ts","m4v","mpg","mpeg").contains(ext(f));}
    private void refresh(){
        JSONArray result=new JSONArray();File[] files=mediaDir.listFiles(f->f.isFile()&&isMedia(f));if(files!=null){Arrays.sort(files,Comparator.comparingLong(File::lastModified).reversed());int count=0;for(File f:files){if(count++>=100)break;try{boolean audio=isAudio(f);String thumb="";File preview=new File(thumbDir,Integer.toHexString(f.getName().hashCode())+"-"+f.lastModified()+".jpg");if(!preview.isFile()){try(MediaMetadataRetriever mmr=new MediaMetadataRetriever()){mmr.setDataSource(f.getAbsolutePath());audio=mmr.extractMetadata(MediaMetadataRetriever.METADATA_KEY_HAS_VIDEO)==null;Bitmap b=audio?null:mmr.getScaledFrameAtTime(0,MediaMetadataRetriever.OPTION_CLOSEST_SYNC,288,162);if(b!=null){try(OutputStream out=new FileOutputStream(preview)){b.compress(Bitmap.CompressFormat.JPEG,83,out);}b.recycle();}}catch(Exception ignored){}}if(preview.isFile())thumb=preview.getAbsolutePath();result.put(new JSONObject().put("title",f.getName()).put("path",f.getAbsolutePath()).put("preview",thumb).put("audio",audio));}catch(Exception ignored){}}}rows=result;revision++;
    }
    private void stopPlayer(){if(playerDialog!=null){Dialog d=playerDialog;playerDialog=null;d.dismiss();}if(audioPlayer!=null){audioPlayer.release();audioPlayer=null;}}
    private void play(File f,boolean preview){
        stopPlayer();try{
            boolean audio=isAudio(f);try(MediaMetadataRetriever mmr=new MediaMetadataRetriever()){mmr.setDataSource(f.getAbsolutePath());audio=mmr.extractMetadata(MediaMetadataRetriever.METADATA_KEY_HAS_VIDEO)==null;}catch(Exception ignored){}
            if(audio){MediaPlayer p=new MediaPlayer();audioPlayer=p;p.setDataSource(f.getAbsolutePath());p.setOnPreparedListener(MediaPlayer::start);p.setOnCompletionListener(v->stopPlayer());p.prepareAsync();Dialog dlg=new AlertDialog.Builder(this).setTitle(preview?"Prévia de áudio (30 s)":"Reproduzindo áudio").setMessage(f.getName()).setPositiveButton("Parar",(d,w)->stopPlayer()).create();playerDialog=dlg;dlg.setOnDismissListener(d->{if(audioPlayer==p){audioPlayer.release();audioPlayer=null;}});dlg.show();if(preview)handler.postDelayed(()->{if(audioPlayer==p)stopPlayer();},30000);}
            else{Dialog d=new Dialog(this,android.R.style.Theme_Material_NoActionBar_Fullscreen);playerDialog=d;VideoView video=new VideoView(this);d.setContentView(video);MediaController controller=new MediaController(this);controller.setAnchorView(video);video.setMediaController(controller);video.setVideoPath(f.getAbsolutePath());video.setOnCompletionListener(v->d.dismiss());video.setOnErrorListener((v,a,b)->{status="Formato não reproduzido pelo Android";d.dismiss();return true;});d.setOnDismissListener(v->video.stopPlayback());d.show();video.start();if(preview)handler.postDelayed(()->{if(playerDialog==d)stopPlayer();},30000);}
        }catch(Exception e){stopPlayer();status="Erro de reprodução: "+e.getMessage();}
    }
    private void export(File f){Uri uri=null;try{String mime=MimeTypeMap.getSingleton().getMimeTypeFromExtension(ext(f));ContentValues cv=new ContentValues();cv.put(MediaStore.Downloads.DISPLAY_NAME,f.getName());cv.put(MediaStore.Downloads.MIME_TYPE,mime==null?"application/octet-stream":mime);cv.put(MediaStore.Downloads.RELATIVE_PATH,"Download/Mito Games Clip");cv.put(MediaStore.Downloads.IS_PENDING,1);uri=getContentResolver().insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI,cv);if(uri==null)throw new IOException("MediaStore indisponível");try(OutputStream out=getContentResolver().openOutputStream(uri)){if(out==null)throw new IOException("Destino indisponível");Files.copy(f.toPath(),out);}cv.clear();cv.put(MediaStore.Downloads.IS_PENDING,0);getContentResolver().update(uri,cv,null,null);status="Exportado para Downloads/Mito Games Clip";}catch(Exception e){if(uri!=null)getContentResolver().delete(uri,null,null);status="Falha ao exportar: "+e.getMessage();}}
    @Override protected void onDestroy(){cancel.set(true);stopPlayer();work.shutdown();super.onDestroy();}
}
