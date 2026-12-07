package com.telegramwatch.fmc;

import android.Manifest;
import android.app.*;
import android.bluetooth.*;
import android.bluetooth.le.*;
import android.content.*;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.net.Uri;
import android.os.*;
import android.security.keystore.*;
import android.text.InputType;
import android.util.Base64;
import android.view.*;
import android.widget.*;
import org.drinkless.tdlib.Client;
import org.drinkless.tdlib.TdApi;
import org.json.JSONObject;
import java.io.File;
import java.lang.reflect.Field;
import java.security.*;
import java.util.*;
import javax.crypto.*;
import javax.crypto.spec.GCMParameterSpec;

public final class MainActivity extends Activity {
 static final int BG=0xff101820,CARD=0xff1e2b38,FG=0xffeff6ff,MUTED=0xff9cb0c1,BLUE=0xff229ed9;
 static final String ALIAS="telegramwatch.local.v1";
 Client client; int apiId; String apiHash; byte[] databaseKey;
 LinearLayout root,body; TextView status; ScrollView scroll; EditText compose;
 boolean ready=false,closed=false,loading=false; String authState="",info="";
 long activeChat=0; String activeTitle=""; boolean forward=false; final Map<Long,String> titles=new HashMap<>();
 final Handler main=new Handler(Looper.getMainLooper()); long generation=0;

 int dp(int n){return Math.round(n*getResources().getDisplayMetrics().density);}
 GradientDrawable bg(int c,int r){GradientDrawable d=new GradientDrawable();d.setColor(c);d.setCornerRadius(dp(r));return d;}
 LinearLayout col(){LinearLayout l=new LinearLayout(this);l.setOrientation(1);return l;}
 LinearLayout row(){LinearLayout l=new LinearLayout(this);l.setGravity(Gravity.CENTER_VERTICAL);return l;}
 TextView text(String s,int size,int color){TextView t=new TextView(this);t.setText(s);t.setTextColor(color);t.setTextSize(size);t.setPadding(dp(2),dp(5),dp(2),dp(5));return t;}
 Button button(String s,boolean accent,Runnable run){Button b=new Button(this);b.setAllCaps(false);b.setText(s);b.setTextColor(FG);b.setBackground(bg(accent?BLUE:CARD,22));b.setOnClickListener(v->run.run());return b;}
 void addButton(LinearLayout l,String s,boolean accent,Runnable r){LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,dp(50));p.setMargins(0,dp(5),0,dp(5));l.addView(button(s,accent,r),p);}
 void toast(String s){Toast.makeText(this,s,Toast.LENGTH_LONG).show();}
 void layout(String title,boolean secure){if(secure)getWindow().addFlags(WindowManager.LayoutParams.FLAG_SECURE);else getWindow().clearFlags(WindowManager.LayoutParams.FLAG_SECURE);root=col();root.setBackgroundColor(BG);root.setPadding(dp(16),dp(12),dp(16),dp(12));setContentView(root);LinearLayout head=row();ImageView icon=new ImageView(this);icon.setImageResource(R.drawable.telegram_watch);head.addView(icon,new LinearLayout.LayoutParams(dp(44),dp(44)));TextView h=text(title,23,FG);h.setTypeface(null,Typeface.BOLD);head.addView(h,new LinearLayout.LayoutParams(0,-2,1));if(ready)head.addView(button("Настройки",false,this::settings));root.addView(head);status=text(info,13,MUTED);root.addView(status);scroll=new ScrollView(this);body=col();scroll.addView(body);root.addView(scroll,new LinearLayout.LayoutParams(-1,0,1));}
 void note(String s){info=s;if(status!=null)status.setText(s);}
 EditText field(String hint,int type){EditText e=new EditText(this);e.setHint(hint);e.setInputType(type);e.setTextColor(FG);e.setHintTextColor(MUTED);e.setPadding(dp(12),dp(12),dp(12),dp(12));e.setBackground(bg(CARD,18));LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.setMargins(0,dp(8),0,dp(8));body.addView(e,p);return e;}
 android.content.SharedPreferences prefs(){return getSharedPreferences("local",MODE_PRIVATE);}
 SecretKey storeKey()throws Exception{KeyStore ks=KeyStore.getInstance("AndroidKeyStore");ks.load(null);if(ks.containsAlias(ALIAS))return (SecretKey)ks.getKey(ALIAS,null);KeyGenerator g=KeyGenerator.getInstance("AES","AndroidKeyStore");g.init(new KeyGenParameterSpec.Builder(ALIAS,KeyProperties.PURPOSE_ENCRYPT|KeyProperties.PURPOSE_DECRYPT).setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build());return g.generateKey();}
 void saveCredentials()throws Exception{JSONObject j=new JSONObject().put("id",apiId).put("hash",apiHash).put("db",Base64.encodeToString(databaseKey,Base64.NO_WRAP));Cipher c=Cipher.getInstance("AES/GCM/NoPadding");c.init(Cipher.ENCRYPT_MODE,storeKey());String val=Base64.encodeToString(c.getIV(),Base64.NO_WRAP)+"."+Base64.encodeToString(c.doFinal(j.toString().getBytes(java.nio.charset.StandardCharsets.UTF_8)),Base64.NO_WRAP);if(!prefs().edit().putString("creds",val).commit())throw new IllegalStateException();}
 boolean restore(){try{String val=prefs().getString("creds",null);if(val==null)return false;String[] p=val.split("\\.");Cipher c=Cipher.getInstance("AES/GCM/NoPadding");c.init(Cipher.DECRYPT_MODE,storeKey(),new GCMParameterSpec(128,Base64.decode(p[0],Base64.NO_WRAP)));JSONObject j=new JSONObject(new String(c.doFinal(Base64.decode(p[1],Base64.NO_WRAP)),java.nio.charset.StandardCharsets.UTF_8));apiId=j.getInt("id");apiHash=j.getString("hash");databaseKey=Base64.decode(j.getString("db"),Base64.NO_WRAP);return true;}catch(Exception e){return false;}}
 @Override public void onCreate(Bundle state){super.onCreate(state);getWindow().setStatusBarColor(BG);getWindow().setNavigationBarColor(BG);forward=false;credentials();}
 void credentials(){
 diag=false;layout("Telegram CMF",true);
 body.addView(text("Вход в Telegram",20,FG));
 body.addView(text("API ID и Hash задаются при сборке. Пользователь вводит только данные входа Telegram.",14,MUTED));
 if(BuildConfig.TG_API_ID>0 && BuildConfig.TG_API_HASH.matches("[0-9a-fA-F]{32}")){
 addButton(body,"Войти в Telegram",true,()->{try{if(!restore()){apiId=BuildConfig.TG_API_ID;apiHash=BuildConfig.TG_API_HASH;databaseKey=new byte[32];new SecureRandom().nextBytes(databaseKey);saveCredentials();}start();}catch(Exception e){note("Ошибка сохранения сеанса");}});
 }else{body.addView(text("Эта сборка без зарегистрированных данных Telegram. Вход отключён.",16,MUTED));}
 addButton(body,"Проверка Bluetooth FMC",false,this::diagnostics);
 }
 BluetoothLeScanner scanner;ScanCallback scanCallback;final Set<String> found=new HashSet<>();boolean diag=false;
 final Runnable pollLink=new Runnable(){public void run(){if(diag&&!closed){note(BridgeService.status);main.postDelayed(this,500);}}};
 void diagnostics(){layout("Связь с CMF",false);diag=true;main.removeCallbacks(pollLink);main.post(pollLink);
 body.addView(text("Только тест PING. Переписки не передаются по непроверенному BLE-каналу.",15,MUTED));
 addButton(body,"Найти часы",true,this::scanWatches);
 addButton(body,"Отключить",false,()->{stopScan();stopService(new Intent(this,BridgeService.class));});
 addButton(body,"Назад",false,()->{diag=false;stopScan();credentials();});
 }
 void stopScan(){if(scanner!=null&&scanCallback!=null)try{scanner.stopScan(scanCallback);}catch(Exception ignored){}scanner=null;scanCallback=null;}
 void scanWatches(){
 String[] p=Build.VERSION.SDK_INT>=31?new String[]{Manifest.permission.BLUETOOTH_SCAN,Manifest.permission.BLUETOOTH_CONNECT}:new String[]{Manifest.permission.ACCESS_FINE_LOCATION};
 for(String x:p)if(checkSelfPermission(x)!=PackageManager.PERMISSION_GRANTED){requestPermissions(p,42);return;}
 BluetoothManager bm=getSystemService(BluetoothManager.class);BluetoothAdapter adapter=bm==null?null:bm.getAdapter();
 if(adapter==null||!adapter.isEnabled()){toast("Включи Bluetooth");return;}
 stopScan();found.clear();scanner=adapter.getBluetoothLeScanner();if(scanner==null){toast("BLE недоступен");return;}
 scanCallback=new ScanCallback(){@Override public void onScanResult(int type,ScanResult result){try{String n=result.getScanRecord()==null?null:result.getScanRecord().getDeviceName();if(n==null)n=result.getDevice().getName();String a=result.getDevice().getAddress();if(n==null||!n.toLowerCase(Locale.ROOT).contains("cmf")||!found.add(a))return;final String title=n;main.post(()->{if(diag)addButton(body,title+" · "+a,false,()->{stopScan();if(BridgeService.running){toast("Сначала отключи часы");return;}startForegroundService(new Intent(MainActivity.this,BridgeService.class).putExtra("address",a));});});}catch(Exception ignored){}} @Override public void onScanFailed(int error){main.post(()->toast("Ошибка BLE "+error));}};
 try{scanner.startScan(scanCallback);main.postDelayed(this::stopScan,12000);toast("Поиск часов");}catch(Exception e){toast("Ошибка сканирования");}
 }
 @Override public void onRequestPermissionsResult(int r,String[] p,int[] g){super.onRequestPermissionsResult(r,p,g);if(r==42&&diag){for(int a:g)if(a!=PackageManager.PERMISSION_GRANTED)return;scanWatches();}}
 void qrLogin(Object a){layout("Вход по QR",true);String link=str(a,"link");body.addView(text("Открой Telegram на другом авторизованном устройстве → Настройки → Устройства → Подключить устройство.",15,FG));try{com.google.zxing.common.BitMatrix matrix=new com.google.zxing.qrcode.QRCodeWriter().encode(link,com.google.zxing.BarcodeFormat.QR_CODE,320,320);android.graphics.Bitmap b=android.graphics.Bitmap.createBitmap(320,320,android.graphics.Bitmap.Config.ARGB_8888);for(int y=0;y<320;y++)for(int x=0;x<320;x++)b.setPixel(x,y,matrix.get(x,y)?Color.BLACK:Color.WHITE);ImageView image=new ImageView(this);image.setImageBitmap(b);body.addView(image,new LinearLayout.LayoutParams(-1,dp(280)));}catch(Exception e){note("Ошибка QR");}}
 static Object get(Object o,String f){try{return o.getClass().getField(f).get(o);}catch(Exception e){return null;}}
 static long num(Object o,String f){Object x=get(o,f);return x instanceof Number?((Number)x).longValue():0;}
 static String str(Object o,String f){Object x=get(o,f);return x instanceof String?(String)x:"";}
 static String kind(Object o){return o==null?"":o.getClass().getSimpleName();}
 static TdApi.Object obj(String type,Object... fields)throws Exception{Class<?> k=Class.forName("org.drinkless.tdlib.TdApi$"+type);TdApi.Object o=(TdApi.Object)k.getConstructor().newInstance();for(int i=0;i<fields.length;i+=2){Field f=k.getField((String)fields[i]);f.set(o,fields[i+1]);}return o;}
 interface Result {void accept(TdApi.Object value);}
 @SuppressWarnings({"rawtypes","unchecked"}) void request(String type,Result callback,Object... fields){if(client==null||closed)return;try{TdApi.Function f=(TdApi.Function)obj(type,fields);client.send(f,v->main.post(()->{if(!closed)callback.accept(v);}));}catch(Exception e){note("Несовместимый метод TDLib: "+type);loading=false;}}
 boolean error(TdApi.Object r){if(!"Error".equals(kind(r)))return false;String s=str(r,"message");if(!s.matches("[A-Z0-9_ :.-]{1,100}"))s="Запрос отклонён";note("Telegram: "+num(r,"code")+" · "+s);return true;}
 void ok(TdApi.Object r){error(r);}
 void start(){if(client!=null)return;layout("Telegram CMF",true);note("Подключение к Telegram…");try{Client.execute(new TdApi.SetLogVerbosityLevel(0));client=Client.create(v->main.post(()->update(v)),null,null);}catch(Throwable t){note("TDLib не запустилась: "+t.getClass().getSimpleName());}}
 void update(TdApi.Object v){if(closed)return;String k=kind(v);if(k.equals("UpdateAuthorizationState")){Object a=get(v,"authorizationState");authState=kind(a);authorization(a);return;}if(k.equals("UpdateNewMessage")&&ready){Object m=get(v,"message");long id=num(m,"chatId");if(forward&&id==activeChat&&!Boolean.TRUE.equals(get(m,"isOutgoing")))notifyWatch(activeTitle,messageText(m));if(id==activeChat&&compose!=null){main.removeCallbacks(refreshHistory);main.postDelayed(refreshHistory,450);}}}
 final Runnable refreshHistory=()->{if(ready&&activeChat!=0&&compose!=null)history(false);};
 void authorization(Object a){switch(authState){
 case "AuthorizationStateWaitTdlibParameters":
 request("SetTdlibParameters",this::ok,"useTestDc",false,"databaseDirectory",new File(getFilesDir(),"tdlib").getAbsolutePath(),"filesDirectory",new File(getFilesDir(),"tdfiles").getAbsolutePath(),"databaseEncryptionKey",databaseKey,"useFileDatabase",true,"useChatInfoDatabase",true,"useMessageDatabase",true,"useSecretChats",false,"apiId",apiId,"apiHash",apiHash,"systemLanguageCode","ru","deviceModel",Build.MODEL,"systemVersion",Build.VERSION.RELEASE,"applicationVersion","0.1");break;
 case "AuthorizationStateWaitPhoneNumber":authForm("Номер телефона","+7…",InputType.TYPE_CLASS_PHONE,"SetAuthenticationPhoneNumber","phoneNumber");addButton(body,"Вход по QR",true,()->request("RequestQrCodeAuthentication",this::ok,"otherUserIds",new long[0]));break;
 case "AuthorizationStateWaitOtherDeviceConfirmation":qrLogin(a);break;
 case "AuthorizationStateWaitCode":authForm("Код от Telegram","Код",InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD,"CheckAuthenticationCode","code");break;
 case "AuthorizationStateWaitPassword":authForm("Пароль двухэтапной защиты","Пароль",InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD,"CheckAuthenticationPassword","password");break;
 case "AuthorizationStateWaitEmailAddress":authForm("Telegram запрашивает email","Email",InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_EMAIL_ADDRESS,"SetAuthenticationEmailAddress","emailAddress");break;
 case "AuthorizationStateWaitEmailCode":layout("Telegram Watch",true);body.addView(text("Код из email",21,FG));EditText emailCode=field("Код",InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD);addButton(body,"Продолжить",true,()->{try{TdApi.Object code=obj("EmailAddressAuthenticationCode","code",emailCode.getText().toString().trim());request("CheckAuthenticationEmailCode",this::ok,"code",code);emailCode.setText("");}catch(Exception e){note("Этап email не поддерживается этой версией TDLib");}});break;
 case "AuthorizationStateReady":ready=true;note("Аккаунт подключён");chats();break;
 case "AuthorizationStateClosed":ready=false;client=null;activeChat=0;forward=false;credentials();break;
 case "AuthorizationStateLoggingOut":case "AuthorizationStateClosing":ready=false;note("Завершение сеанса…");break;
 default:ready=false;layout("Telegram Watch",true);note("Дополнительный этап входа: "+authState);body.addView(text("Этот этап пока не реализован. Не передавай код другим людям.",15,MUTED));break;
 }}
 void authForm(String title,String hint,int type,String method,String param){layout("Telegram Watch",true);note("");body.addView(text(title,21,FG));EditText e=field(hint,type);addButton(body,"Продолжить",true,()->{String s=e.getText().toString().trim();if(s.isEmpty())return;request(method,this::ok,param,s);if(!param.equals("phoneNumber"))e.setText("");});}
 void chats(){if(!ready)return;activeChat=0;forward=false;compose=null;long gen=++generation;layout("Telegram",false);note("Чаты · загрузка");addButton(body,"Обновить чаты",false,this::chats);try{TdApi.Object list=obj("ChatListMain");request("LoadChats",r->{if(gen!=generation)return;request("GetChats",x->{if(gen!=generation||error(x))return;Object arr=get(x,"chatIds");if(!(arr instanceof long[])){note("Нет чатов");return;}long[] ids=(long[])arr;note("Чатов в списке: "+ids.length);for(long id:ids){request("GetChat",z->{if(gen!=generation||error(z))return;String title=str(z,"title");if(title.isEmpty())title="Чат";titles.put(id,title);final String t=title;addButton(body,t,false,()->openChat(id,t));},"chatId",id);}},"chatList",list,"limit",40);},"chatList",list,"limit",40);}catch(Exception e){note("Ошибка подготовки списка");}}
 void openChat(long id,String title){activeChat=id;activeTitle=title;forward=false;layout(title,false);addButton(root,"← Список чатов",false,this::chats);LinearLayout r=row();compose=new EditText(this);compose.setHint("Сообщение");compose.setTextColor(FG);compose.setHintTextColor(MUTED);compose.setBackground(bg(CARD,20));compose.setPadding(dp(12),dp(8),dp(12),dp(8));compose.setMaxLines(4);r.addView(compose,new LinearLayout.LayoutParams(0,-2,1));r.addView(button("Отправить",true,this::sendMessage));root.addView(r);history(true);}
 void history(boolean clear){if(activeChat==0)return;long id=activeChat,gen=++generation;request("GetChatHistory",v->{if(gen!=generation||activeChat!=id||error(v))return;body.removeAllViews();Object arr=get(v,"messages");if(!(arr instanceof Object[]))return;Object[] ms=(Object[])arr;for(int i=ms.length-1;i>=0;i--){Object m=ms[i];if(m==null)continue;String msg=messageText(m);if(msg.isEmpty())continue;boolean own=Boolean.TRUE.equals(get(m,"isOutgoing"));LinearLayout bubble=col();bubble.setPadding(dp(13),dp(8),dp(13),dp(8));bubble.setBackground(bg(own?0xff16496b:CARD,22));bubble.addView(text(msg,16,FG));Button send=button("На часы",false,()->notifyWatch(activeTitle,msg));bubble.addView(send);LinearLayout.LayoutParams p=new LinearLayout.LayoutParams(-1,-2);p.setMargins(own?dp(40):0,dp(4),own?0:dp(40),dp(4));body.addView(bubble,p);}note("Сообщения · "+ms.length);scroll.post(()->scroll.fullScroll(View.FOCUS_DOWN));},"chatId",id,"fromMessageId",0L,"offset",0,"limit",30,"onlyLocal",false);}
 String messageText(Object m){Object c=get(m,"content");if("MessageText".equals(kind(c)))return str(get(c,"text"),"text");return "[Медиа или служебное сообщение]";}
 void sendMessage(){if(compose==null||activeChat==0)return;String s=compose.getText().toString().trim();if(s.isEmpty())return;try{TdApi.Object ft=obj("FormattedText","text",s,"entities",new TdApi.TextEntity[0]);TdApi.Object input=obj("InputMessageText","text",ft);final long target=activeChat;final EditText editor=compose;request("SendMessage",v->{if(error(v))return;if(activeChat==target&&compose==editor){if(editor.getText().toString().trim().equals(s))editor.setText("");history(false);}},"chatId",target,"inputMessageContent",input);}catch(Exception e){note("Ошибка подготовки сообщения");}}
 void settings(){if(!ready)return;final long chat=activeChat;final String title=activeTitle;compose=null;++generation;layout("Настройки",false);body.addView(text("Часы CMF",21,FG));body.addView(text("Передача идёт через обычные уведомления Android и Nothing X. Добавь Telegram Watch в список приложений уведомлений Nothing X. Отдельный чат на экране приложения FMC пока недоступен.",15,MUTED));if(chat!=0){CheckBox box=new CheckBox(this);box.setText("Показывать новые сообщения текущего чата на часах");box.setTextColor(FG);box.setChecked(forward);box.setOnCheckedChangeListener((v,x)->{forward=x;if(x)ensureNotifications();});body.addView(box);}addButton(body,"Проверочное уведомление",true,()->notifyWatch("Telegram Watch","Проверка связи с часами"));addButton(body,"Вернуться",false,()->{if(chat!=0){boolean f=forward;openChat(chat,title);forward=f;}else chats();});addButton(body,"Выйти из Telegram",false,()->new AlertDialog.Builder(this).setMessage("Завершить этот сеанс Telegram?").setNegativeButton("Отмена",null).setPositiveButton("Выйти",(d,i)->request("LogOut",this::ok)).show());}
 boolean ensureNotifications(){if(Build.VERSION.SDK_INT>=33&&checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS)!=PackageManager.PERMISSION_GRANTED){requestPermissions(new String[]{Manifest.permission.POST_NOTIFICATIONS},12);toast("Разреши уведомления и повтори отправку");return false;}return true;}
 void notifyWatch(String title,String msg){if(!ensureNotifications())return;NotificationManager nm=getSystemService(NotificationManager.class);nm.createNotificationChannel(new NotificationChannel("watch","Сообщения для часов",NotificationManager.IMPORTANCE_DEFAULT));Notification.Builder n=new Notification.Builder(this,"watch").setSmallIcon(android.R.drawable.stat_notify_chat).setContentTitle(title).setContentText(msg).setStyle(new Notification.BigTextStyle().bigText(msg)).setVisibility(Notification.VISIBILITY_PRIVATE).setAutoCancel(true);nm.notify(31,n.build());toast("Уведомление Android отправлено; доставку на часы контролирует Nothing X");}
 @Override public void onDestroy(){closed=true;main.removeCallbacksAndMessages(null);if(client!=null){try{client.send(new TdApi.Close(),null);}catch(Exception ignored){}}stopScan();diag=false;super.onDestroy();}
}
