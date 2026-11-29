package com.hatoriel.app;

import android.content.Context;
import java.io.*;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.Locale;
import org.json.*;

final class LocalRuntime {
    static { System.loadLibrary("hatoriel_local"); }
    static final String MODEL="qwen2.5-0.5b-instruct-q4_k_m.gguf";
    static final String SHA="74a4da8c9fdbcd15bd1f6d01d621410d31c6fc00986f5eb687824e7b93d7a9db";
    private final ChatTransport transport;
    private final ChatTransport.Chunk chunk;
    private final ByteArrayOutputStream bytes=new ByteArrayOutputStream();
    private long lastUpdate;
    private LocalRuntime(ChatTransport transport,ChatTransport.Chunk chunk){this.transport=transport;this.chunk=chunk;}
    private native byte[] nativeGenerate(byte[] path,byte[][] roles,byte[][] contents,int context,int threads);
    // Native callback: null is a cancellation heartbeat, bytes can split UTF-8 code points.
    private boolean accept(byte[] part){
        if(transport.isCancelled()||Thread.currentThread().isInterrupted())return false;
        if(part==null)return true;
        if(part.length>262144-bytes.size())return false;
        bytes.write(part,0,part.length);
        long now=android.os.SystemClock.elapsedRealtime();
        if(now-lastUpdate>=100){
            try{chunk.accept(StandardCharsets.UTF_8.newDecoder().decode(ByteBuffer.wrap(bytes.toByteArray())).toString());lastUpdate=now;}
            catch(java.nio.charset.CharacterCodingException ignored){}
        }
        return !transport.isCancelled();
    }
    static String request(Context app,JSONArray messages,ChatTransport transport,ChatTransport.Chunk chunk)throws Exception{
        File model=ModelImport.selected(app);
        if(!model.isFile())model=bundled(app,transport);
        DeviceProfile d=DeviceProfile.read(app);
        String profile=app.getSharedPreferences("hatoriel_chat",Context.MODE_PRIVATE).getString("runtime_profile","Balanced");
        if(d.powerSave)profile="Eco";
        int context=DeviceProfile.context(profile),threads=DeviceProfile.threads(d.cores,profile);
        if(!d.arm64||d.lowMemory||d.thermal>=3||DeviceProfile.estimate(model.length(),context)>d.budget())
            throw new IOException("Недостатньо доступної RAM або пристрій перегрітий. Закрий зайві програми, обери Eco або меншу модель.");
        if(messages.length()<2||messages.length()>33)throw new IOException("Некоректний контекст");
        byte[][] roles=new byte[messages.length()][],contents=new byte[messages.length()][];
        for(int i=0;i<messages.length();i++){
            JSONObject item=messages.getJSONObject(i);
            String role=item.getString("role"),content=item.getString("content");
            if(!(i==0?"system".equals(role):"user".equals(role)||"assistant".equals(role))||content.indexOf(0)>=0)throw new IOException("Некоректне повідомлення");
            roles[i]=role.getBytes(StandardCharsets.UTF_8);contents[i]=content.getBytes(StandardCharsets.UTF_8);
        }
        LocalRuntime runtime=new LocalRuntime(transport,chunk);
        byte[] err=runtime.nativeGenerate(model.getCanonicalPath().getBytes(StandardCharsets.UTF_8),roles,contents,context,threads);
        if(transport.isCancelled())throw new InterruptedIOException("Cancelled");
        if(err!=null)throw new IOException(new String(err,StandardCharsets.UTF_8));
        String result=StandardCharsets.UTF_8.newDecoder().decode(ByteBuffer.wrap(runtime.bytes.toByteArray())).toString();
        if(result.trim().isEmpty())throw new IOException("Порожня відповідь");
        return result;
    }
    private static synchronized File bundled(Context app,ChatTransport transport)throws Exception{
        File dir=ModelImport.directory(app),dest=new File(dir,"bundled-102.gguf");
        if(dest.isFile()&&dest.length()>24)return dest;
        File tmp=File.createTempFile("bundled-",".tmp",dir);
        try(InputStream in=app.getAssets().open(MODEL);FileOutputStream out=new FileOutputStream(tmp)){
            MessageDigest digest=MessageDigest.getInstance("SHA-256");
            byte[] buf=new byte[128*1024];int n;long total=0;
            while((n=in.read(buf))!=-1){
                if(transport.isCancelled())throw new InterruptedIOException("Cancelled");
                if(dir.getUsableSpace()<n+32L*1024*1024)throw new IOException("Недостатньо місця для локальної моделі");
                total+=n;if(total>600L*1024*1024)throw new IOException("Bundled model too large");
                digest.update(buf,0,n);out.write(buf,0,n);
            }
            StringBuilder hash=new StringBuilder();for(byte b:digest.digest())hash.append(String.format(Locale.ROOT,"%02x",b&255));
            if(!SHA.equals(hash.toString()))throw new IOException("SHA-256 комплектної моделі не збігається");
            out.getFD().sync();
            android.system.Os.rename(tmp.getAbsolutePath(),dest.getAbsolutePath());
            return dest;
        }finally{if(tmp.exists())tmp.delete();}
    }
}
