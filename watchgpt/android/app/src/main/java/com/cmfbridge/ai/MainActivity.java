package com.cmfbridge.ai;
import android.Manifest;
import android.app.*;
import android.bluetooth.*;
import android.bluetooth.le.*;
import android.content.*;
import android.content.pm.PackageManager;
import android.os.*;
import android.graphics.Color;
import android.view.View;
import android.widget.*;
import java.util.*;

public class MainActivity extends Activity {
 TextView account; String[] lastModels; CheckBox auto,bind; TextView status; Spinner models; LinearLayout results; BluetoothLeScanner scanner; ScanCallback cb; Handler h=new Handler(Looper.getMainLooper()); Set<String> found=new HashSet<>();
 final Runnable update=new Runnable(){public void run(){status.setText(BridgeService.status); account.setText(ChatAccount.status); if(lastModels!=ChatAccount.modelIds){lastModels=ChatAccount.modelIds; models.setAdapter(new ArrayAdapter<String>(MainActivity.this,android.R.layout.simple_spinner_dropdown_item,ChatAccount.modelNames));} h.postDelayed(this,500);}};
 int dp(int n){return (int)(n*getResources().getDisplayMetrics().density);}
 TextView label(String text,int size){TextView t=new TextView(this);t.setText(text);t.setTextSize(size);t.setTextColor(Color.WHITE);t.setPadding(0,dp(8),0,dp(8));return t;}
 Button button(String text,Runnable action){Button b=new Button(this);b.setText(text);b.setOnClickListener(v->action.run());return b;}
 public void onCreate(Bundle b){super.onCreate(b);ScrollView s=new ScrollView(this);LinearLayout l=new LinearLayout(this);l.setOrientation(1);l.setPadding(dp(20),dp(28),dp(20),dp(20));l.setBackgroundColor(0xff101719);s.addView(l);setContentView(s);l.addView(label("WatchGPT",30));l.addView(label("CMF Watch 3 Pro · FMC",15));account=label(ChatAccount.status,16);l.addView(account);l.addView(button("Continue with ChatGPT",()->ChatAccount.login(this)));l.addView(button("Manage usage",()->startActivity(new Intent(Intent.ACTION_VIEW,android.net.Uri.parse("https://chatgpt.com/settings/usage")))));l.addView(button("Выйти из аккаунта",()->{if(ChatAccount.busy||BridgeService.running){toast("Сначала отключи мост и дождись завершения входа");return;}ChatAccount.clear(this);}));models=new Spinner(this);models.setOnItemSelectedListener(new android.widget.AdapterView.OnItemSelectedListener(){public void onItemSelected(AdapterView<?> p,View v,int pos,long id){if(pos>=0&&pos<ChatAccount.modelIds.length)ChatAccount.model=ChatAccount.modelIds[pos];}public void onNothingSelected(AdapterView<?> p){}});l.addView(models);ChatAccount.restore(this);auto=new CheckBox(this);auto.setText("Разрешить автоматические запросы (до 10 за сеанс)");l.addView(auto);bind=new CheckBox(this);bind.setText("Разрешить обычную привязку, если отдельный канал не работает (может отключить Nothing X)");l.addView(bind);l.addView(button("Найти часы",this::scan));l.addView(button("Отключить",()->{stopScan();stopService(new Intent(this,BridgeService.class));}));results=new LinearLayout(this);results.setOrientation(1);l.addView(results);status=label(BridgeService.status,16);l.addView(status);l.addView(label("Вход только на auth.openai.com. Токены защищены Android Keystore. Не отправляй чувствительные данные через BLE. Это неофициальный тестовый клиент.",13));}
 @Override protected void onResume(){super.onResume();h.post(update);}
 @Override protected void onPause(){h.removeCallbacks(update);stopScan();super.onPause();}
 void scan(){if(!ChatAccount.ready()){toast("Сначала войди в ChatGPT и дождись списка моделей");return;}if(!auto.isChecked()){toast("Для этой версии необходимо явно разрешить автоматические запросы");return;}String[] p=Build.VERSION.SDK_INT>=31?new String[]{Manifest.permission.BLUETOOTH_SCAN,Manifest.permission.BLUETOOTH_CONNECT}:new String[]{Manifest.permission.ACCESS_FINE_LOCATION};for(String x:p)if(checkSelfPermission(x)!=PackageManager.PERMISSION_GRANTED){requestPermissions(p,10);return;}BluetoothAdapter adapter=getSystemService(BluetoothManager.class).getAdapter();if(adapter==null||!adapter.isEnabled()){toast("Включи Bluetooth");return;}stopScan();found.clear();results.removeAllViews();scanner=adapter.getBluetoothLeScanner();if(scanner==null){toast("BLE недоступен");return;}cb=new ScanCallback(){@Override public void onScanResult(int type,ScanResult r){String name=r.getScanRecord()==null?null:r.getScanRecord().getDeviceName();if(name==null)name=r.getDevice().getName();String a=r.getDevice().getAddress();if(name==null||!name.toLowerCase(Locale.ROOT).contains("cmf")||!found.add(a))return;String n=name;runOnUiThread(()->results.addView(button(n+"  "+a,()->connect(a))));} @Override public void onScanFailed(int e){runOnUiThread(()->toast("Ошибка поиска: "+e));}};try{scanner.startScan(cb);toast("Поиск CMF Watch: 12 секунд");h.postDelayed(this::stopScan,12000);}catch(Exception e){toast("Ошибка Bluetooth");}}
 void stopScan(){if(scanner!=null&&cb!=null)try{scanner.stopScan(cb);}catch(Exception ignored){} cb=null;scanner=null;}
 void connect(String address){stopScan();if(!ChatAccount.ready()||!auto.isChecked())return;if(BridgeService.running){toast("Сначала отключи текущие часы");return;}Intent i=new Intent(this,BridgeService.class).putExtra("address",address).putExtra("bind",bind.isChecked());startForegroundService(i);}
 void toast(String s){Toast.makeText(this,s,Toast.LENGTH_LONG).show();}
 @Override public void onRequestPermissionsResult(int r,String[] p,int[] g){super.onRequestPermissionsResult(r,p,g);if(r==10&&g.length>0){for(int x:g)if(x!=PackageManager.PERMISSION_GRANTED)return;scan();}}
}
