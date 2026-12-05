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
 EditText key; CheckBox auto,bind; TextView status; Spinner models; LinearLayout results; BluetoothLeScanner scanner; ScanCallback cb; Handler h=new Handler(Looper.getMainLooper()); Set<String> found=new HashSet<>();
 final Runnable update=new Runnable(){public void run(){status.setText(BridgeService.status); h.postDelayed(this,500);}};
 int dp(int n){return (int)(n*getResources().getDisplayMetrics().density);}
 TextView label(String text,int size){TextView t=new TextView(this);t.setText(text);t.setTextSize(size);t.setTextColor(Color.WHITE);t.setPadding(0,dp(8),0,dp(8));return t;}
 Button button(String text,Runnable action){Button b=new Button(this);b.setText(text);b.setOnClickListener(v->action.run());return b;}
 public void onCreate(Bundle b){super.onCreate(b);ScrollView s=new ScrollView(this);LinearLayout l=new LinearLayout(this);l.setOrientation(1);l.setPadding(dp(20),dp(28),dp(20),dp(20));l.setBackgroundColor(0xff101719);s.addView(l);setContentView(s);l.addView(label("CMF AI Bridge",30));l.addView(label("OpenRouter · FMC ABI 1.1+",15));key=new EditText(this);key.setHint("API-ключ OpenRouter");key.setInputType(129);key.setSaveEnabled(false);l.addView(key);models=new Spinner(this);models.setAdapter(new ArrayAdapter<String>(this,android.R.layout.simple_spinner_dropdown_item,new String[]{"openrouter/free"}));l.addView(models);auto=new CheckBox(this);auto.setText("Разрешить автоматические запросы (до 10 за сеанс)");l.addView(auto);bind=new CheckBox(this);bind.setText("Разрешить обычную привязку, если отдельный канал не работает (может отключить Nothing X)");l.addView(bind);l.addView(button("Найти часы",this::scan));l.addView(button("Отключить",()->{stopScan();stopService(new Intent(this,BridgeService.class));}));results=new LinearLayout(this);results.setOrientation(1);l.addView(results);status=label(BridgeService.status,16);l.addView(status);l.addView(label("Ключ только в памяти телефона. Не отправляй личные данные через BLE. Совместимость WP3 и работа в фоне не проверены.",13));}
 @Override protected void onResume(){super.onResume();h.post(update);}
 @Override protected void onPause(){h.removeCallbacks(update);stopScan();super.onPause();}
 void scan(){if(key.getText().toString().trim().isEmpty()){toast("Введи API-ключ");return;}if(!auto.isChecked()){toast("Для этой версии необходимо явно разрешить автоматические запросы");return;}String[] p=Build.VERSION.SDK_INT>=31?new String[]{Manifest.permission.BLUETOOTH_SCAN,Manifest.permission.BLUETOOTH_CONNECT}:new String[]{Manifest.permission.ACCESS_FINE_LOCATION};for(String x:p)if(checkSelfPermission(x)!=PackageManager.PERMISSION_GRANTED){requestPermissions(p,10);return;}BluetoothAdapter adapter=getSystemService(BluetoothManager.class).getAdapter();if(adapter==null||!adapter.isEnabled()){toast("Включи Bluetooth");return;}stopScan();found.clear();results.removeAllViews();scanner=adapter.getBluetoothLeScanner();if(scanner==null){toast("BLE недоступен");return;}cb=new ScanCallback(){@Override public void onScanResult(int type,ScanResult r){String name=r.getScanRecord()==null?null:r.getScanRecord().getDeviceName();if(name==null)name=r.getDevice().getName();String a=r.getDevice().getAddress();if(name==null||!name.toLowerCase(Locale.ROOT).contains("cmf")||!found.add(a))return;String n=name;runOnUiThread(()->results.addView(button(n+"  "+a,()->connect(a))));} @Override public void onScanFailed(int e){runOnUiThread(()->toast("Ошибка поиска: "+e));}};try{scanner.startScan(cb);toast("Поиск CMF Watch: 12 секунд");h.postDelayed(this::stopScan,12000);}catch(Exception e){toast("Ошибка Bluetooth");}}
 void stopScan(){if(scanner!=null&&cb!=null)try{scanner.stopScan(cb);}catch(Exception ignored){} cb=null;scanner=null;}
 void connect(String address){stopScan();String k=key.getText().toString().trim();if(k.isEmpty()||!auto.isChecked())return;if(BridgeService.running){toast("Сначала отключи текущие часы");return;}Intent i=new Intent(this,BridgeService.class).putExtra("address",address).putExtra("key",k).putExtra("bind",bind.isChecked());startForegroundService(i);key.setText("");}
 void toast(String s){Toast.makeText(this,s,Toast.LENGTH_LONG).show();}
 @Override public void onRequestPermissionsResult(int r,String[] p,int[] g){super.onRequestPermissionsResult(r,p,g);if(r==10&&g.length>0){for(int x:g)if(x!=PackageManager.PERMISSION_GRANTED)return;scan();}}
}