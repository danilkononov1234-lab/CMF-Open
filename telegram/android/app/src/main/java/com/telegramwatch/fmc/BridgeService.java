package com.telegramwatch.fmc;
import android.app.*;
import android.content.*;
import android.os.*;
import android.bluetooth.*;
import java.io.*;
import java.net.*;
import java.nio.*;
import java.nio.charset.StandardCharsets;
import java.security.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.zip.CRC32;
import javax.crypto.*;
import javax.crypto.spec.*;
import org.json.*;

public class BridgeService extends Service {
 public static volatile String status="Не подключено"; public static volatile boolean running=false;
 volatile boolean active; volatile BluetoothGatt g; Thread worker; boolean allowBind; byte[] session;
 final BlockingQueue<Integer> operations=new LinkedBlockingQueue<>(); final BlockingQueue<Frame> frames=new LinkedBlockingQueue<>(), events=new LinkedBlockingQueue<>(); final BlockingQueue<byte[]> shell=new LinkedBlockingQueue<>();
 BluetoothGattCharacteristic cmd,sw; byte[] rx=new byte[0]; int count; final Set<String> seen=new HashSet<>();
 static final UUID CN=uuid("0000fff1-0000-1000-8000-00805f9b34fb"), CW=uuid("0000fff2-0000-1000-8000-00805f9b34fb"), SN=uuid("77d4ff02-2fe2-2334-0d35-9ccd078f529c"), SW=uuid("77d4ff01-2fe2-2334-0d35-9ccd078f529c"), DN=uuid("02f00000-0000-0000-0000-00000000ffe2"), CCC=uuid("00002902-0000-1000-8000-00805f9b34fb");
 static UUID uuid(String s){return UUID.fromString(s);} static byte[] bytes(int...a){byte[] b=new byte[a.length];for(int i=0;i<a.length;i++)b[i]=(byte)a[i];return b;}
 static byte[] join(byte[]... a){ByteArrayOutputStream out=new ByteArrayOutputStream();for(byte[] b:a)out.write(b,0,b.length);return out.toByteArray();}
 static byte[] utf(String s){return s.getBytes(StandardCharsets.UTF_8);} static byte[] slice(byte[] b,int a,int z){return Arrays.copyOfRange(b,a,z);}
 static byte[] hex(String s){byte[] b=new byte[s.length()/2];for(int i=0;i<b.length;i++)b[i]=(byte)Integer.parseInt(s.substring(i*2,i*2+2),16);return b;}
 static byte[] crc(byte[] b){CRC32 c=new CRC32();c.update(b);long n=c.getValue();return bytes((int)n,(int)(n>>8),(int)(n>>16),(int)(n>>24));}
 static byte[] hash(byte[] b)throws Exception{return MessageDigest.getInstance("SHA-256").digest(b);}
 static byte[] crypt(byte[] k,byte[] b,int mode)throws Exception{Cipher c=Cipher.getInstance("AES/CBC/PKCS5Padding");c.init(mode,new SecretKeySpec(k,"AES"),new IvParameterSpec(hex("5051525354555657606162636465665A")));return c.doFinal(b);}
 static byte[] open(byte[] k,byte[] b)throws Exception{byte[] t=crypt(k,b,Cipher.DECRYPT_MODE);if(t.length<4)throw new IOException("CRC");byte[] p=slice(t,0,t.length-4);if(!Arrays.equals(crc(p),slice(t,t.length-4,t.length)))throw new IOException("CRC");return p;}
 static byte[] frame(int op,byte[] p,byte[] k)throws Exception{byte[] b=join(p,crc(p));if(k!=null)b=crypt(k,b,Cipher.ENCRYPT_MODE);ByteBuffer h=ByteBuffer.allocate(11).order(ByteOrder.BIG_ENDIAN);h.put((byte)245).putShort((short)b.length).putShort((short)65535).putShort((short)1).putShort((short)1).putShort((short)op);return join(h.array(),b);}
 static class Frame{int op;byte[] body;Frame(int o,byte[] b){op=o;body=b;}}
 @Override public IBinder onBind(Intent i){return null;}
 @Override public int onStartCommand(Intent i,int flags,int id){if(running||i==null)return START_NOT_STICKY;allowBind=false;String addr=i.getStringExtra("address");if(addr==null){stopSelf();return START_NOT_STICKY;}NotificationManager nm=getSystemService(NotificationManager.class);nm.createNotificationChannel(new NotificationChannel("bridge","Telegram CMF",NotificationManager.IMPORTANCE_LOW));PendingIntent pi=PendingIntent.getActivity(this,0,new Intent(this,MainActivity.class),PendingIntent.FLAG_IMMUTABLE);startForeground(1,new Notification.Builder(this,"bridge").setContentTitle("Telegram CMF").setContentText("Bluetooth-мост активен").setSmallIcon(android.R.drawable.stat_sys_upload).setContentIntent(pi).setOngoing(true).build());active=true;running=true;worker=new Thread(()->run(addr),"cmf-bridge");worker.start();return START_NOT_STICKY;}
 void run(String addr){try{status="Подключение BLE…";BluetoothDevice d=getSystemService(BluetoothManager.class).getAdapter().getRemoteDevice(addr);g=d.connectGatt(this,false,callback,BluetoothDevice.TRANSPORT_LE);waitOp("подключение",15000);if(!g.discoverServices())throw new IOException("discoverServices");waitOp("сервисы",12000);if(g.requestMtu(247)){try{waitOp("MTU",5000);}catch(Exception e){throw new IOException("Не удалось согласовать MTU",e);}}cmd=find(CW);sw=find(SW);subscribe(find(CN));subscribe(find(SN));subscribe(find(DN));Thread.sleep(600);byte[] secret=secret();try{exchange(0x90a7,bytes(0),0xb0a7,secret,2500);session=secret;}catch(Exception e){if(!allowBind)throw new IOException("Отдельный канал не отвечает; нужна поддержка stub или разрешение обычной привязки");status="Обычная привязка (не нажимай подтверждение во время обмена)";session=bind(secret);}status="Подключено. Открой Telegram CMF на часах.";while(active){Frame f;while((f=events.poll())!=null){byte[] p;try{p=open(session,f.body);}catch(Exception e){continue;}handle(p);}exchange(0x90a7,bytes(0),0xb0a7,session,5000);Thread.sleep(350);}}catch(Exception e){if(active)status="Ошибка: "+(e.getMessage()==null?e.getClass().getSimpleName():e.getMessage());}finally{active=false;session=null;BluetoothGatt x=g;g=null;if(x!=null){try{x.disconnect();x.close();}catch(Exception ignored){}}running=false;stopSelf();}}
 void waitOp(String name,int ms)throws Exception{Integer r=operations.poll(ms,TimeUnit.MILLISECONDS);if(r==null||r!=BluetoothGatt.GATT_SUCCESS)throw new IOException(name+": "+r);}
 BluetoothGattCharacteristic find(UUID id)throws Exception{for(BluetoothGattService s:g.getServices()){BluetoothGattCharacteristic c=s.getCharacteristic(id);if(c!=null)return c;}throw new IOException("Нет BLE характеристики "+id);}
 void subscribe(BluetoothGattCharacteristic c)throws Exception{if(!g.setCharacteristicNotification(c,true))throw new IOException("notify");BluetoothGattDescriptor ds=c.getDescriptor(CCC);if(ds==null)throw new IOException("CCCD");ds.setValue((c.getProperties()&BluetoothGattCharacteristic.PROPERTY_NOTIFY)!=0?BluetoothGattDescriptor.ENABLE_NOTIFICATION_VALUE:BluetoothGattDescriptor.ENABLE_INDICATION_VALUE);if(!g.writeDescriptor(ds))throw new IOException("writeDescriptor");waitOp("подписка",6000);}
 void write(BluetoothGattCharacteristic c,byte[] b)throws Exception{c.setWriteType((c.getProperties()&BluetoothGattCharacteristic.PROPERTY_WRITE)!=0?BluetoothGattCharacteristic.WRITE_TYPE_DEFAULT:BluetoothGattCharacteristic.WRITE_TYPE_NO_RESPONSE);c.setValue(b);if(!g.writeCharacteristic(c))throw new IOException("writeCharacteristic");waitOp("запись",6000);}
 final BluetoothGattCallback callback=new BluetoothGattCallback(){@Override public void onConnectionStateChange(BluetoothGatt b,int st,int newState){if(newState==BluetoothProfile.STATE_CONNECTED)operations.offer(st);else if(newState==BluetoothProfile.STATE_DISCONNECTED){operations.offer(-1);if(active){active=false;status="Bluetooth отключён";if(worker!=null)worker.interrupt();}}} @Override public void onServicesDiscovered(BluetoothGatt b,int s){operations.offer(s);} @Override public void onMtuChanged(BluetoothGatt b,int m,int s){operations.offer(s);} @Override public void onCharacteristicWrite(BluetoothGatt b,BluetoothGattCharacteristic c,int s){operations.offer(s);} @Override public void onDescriptorWrite(BluetoothGatt b,BluetoothGattDescriptor d,int s){operations.offer(s);} @Override public void onCharacteristicChanged(BluetoothGatt b,BluetoothGattCharacteristic c){byte[] v=c.getValue();if(v!=null)notification(c.getUuid(),v.clone());}};
 synchronized void notification(UUID id,byte[] data){if(id.equals(SN)){shell.offer(data);return;}if(!id.equals(CN))return;rx=join(rx,data);while(rx.length>0){int s=0;while(s<rx.length&&(rx[s]&255)!=245)s++;rx=slice(rx,s,rx.length);if(rx.length<11)return;ByteBuffer h=ByteBuffer.wrap(rx).order(ByteOrder.BIG_ENDIAN);int len=h.getShort(1)&65535,c1=h.getShort(3)&65535,op=h.getShort(9)&65535;if(c1==65535&&op==0x48)len-=4;if(len<0||len>4096){rx=slice(rx,1,rx.length);continue;}if(rx.length<11+len)return;byte[] b=slice(rx,11,11+len);rx=slice(rx,11+len,rx.length);if(c1==65535){BlockingQueue<Frame> q=op==0xb0a6?events:frames;if(q.size()<128)q.offer(new Frame(op,b));}}}
 byte[] exchange(int op,byte[] p,int expected,byte[] k,int ms)throws Exception{frames.removeIf(f->f.op==expected);write(cmd,frame(op,p,k));long end=SystemClock.elapsedRealtime()+ms;while(active&&SystemClock.elapsedRealtime()<end){Frame f=frames.poll(Math.max(1,end-SystemClock.elapsedRealtime()),TimeUnit.MILLISECONDS);if(f==null)break;if(f.op!=expected)continue;if(k==null)return f.body;try{return open(k,f.body);}catch(Exception ignored){}}throw new IOException("Нет ответа BLE: "+Integer.toHexString(op));}
 byte[] secret()throws Exception{shell.clear();write(sw,utf("AT GETSECRET\r\n"));String text="";long end=SystemClock.elapsedRealtime()+6000;while(active&&SystemClock.elapsedRealtime()<end){byte[] b=shell.poll(Math.max(1,end-SystemClock.elapsedRealtime()),TimeUnit.MILLISECONDS);if(b==null)break;text+=new String(b,StandardCharsets.UTF_8);java.util.regex.Matcher m=java.util.regex.Pattern.compile("GETSECRET:([0-9a-fA-F]{32}),OK").matcher(text);if(m.find())return hex(m.group(1));if(text.length()>4096)break;}throw new IOException("GETSECRET не отвечает");}
 byte[] bind(byte[] sec)throws Exception{byte[] r1=new byte[16];new SecureRandom().nextBytes(r1);byte[] r=exchange(0x8047,join(r1,hash(join(r1,sec))),0x48,null,6000);if(r.length<48)throw new IOException("Pairing reply");byte[] r2=slice(r,0,16);if(!Arrays.equals(slice(r,16,48),hash(join(r2,sec))))throw new IOException("Pairing challenge");byte[] auth=slice(hash(join(r1,r2,sec)),0,16),phone=join(bytes(0xa5),utf("CMF Watch Pro 2"));write(cmd,frame(0x8049,phone,auth));try{exchange(0x8049,phone,0x49,auth,2000);}catch(Exception e){exchange(0x8049,phone,0x49,auth,6000);}byte[] nonce=exchange(0x804b,bytes(0xa5),0x4c,auth,6000);if(nonce.length<16)throw new IOException("Nonce");byte[] k=slice(hash(join(slice(nonce,0,16),auth)),0,16);exchange(0x804d,bytes(0xa5),0x04,k,6000);exchange(0x90a0,bytes(255),0xb0a0,k,6000);return k;}
 void handle(byte[] b)throws Exception{
 if(b.length<13||b[2]!=84||b[3]!=71||b[4]!=81)return;
 int slot=b[1]&255;if(slot>=32)return;
 byte[] id=slice(b,5,9);
 String q=new String(slice(b,9,b.length),StandardCharsets.UTF_8);
 if(!q.equals("PING"))return;
 String tag=slot+Arrays.toString(id);if(!seen.add(tag))return;
 if(seen.size()>256)seen.clear();
 status="PING получен от часов · слот "+slot;
 send(slot,join(utf("TGR"),id,bytes(0,0,1),utf("BLE OK")));
 status="BLE OK: ответ принят загрузчиком · слот "+slot;
 }
 void send(int slot,byte[] data)throws Exception{for(int i=0;i<20;i++){byte[] r=exchange(0x90a5,join(bytes(slot),data),0xb0a5,session,6000);if(r.length==0)throw new IOException("Empty ACK");if(r[0]==0)return;if(r[0]!=8&&r[0]!=9)throw new IOException("Watch rejected: "+r[0]);Thread.sleep(200);}throw new IOException("Watch busy");}
 static List<byte[]> chunks(String s){List<byte[]> a=new ArrayList<>();ByteArrayOutputStream p=new ByteArrayOutputStream();int n=0;for(int i=0;i<s.length();){int cp=s.codePointAt(i);i+=Character.charCount(cp);byte[] b=utf(new String(Character.toChars(cp)));if(n+b.length>1800)break;if(p.size()+b.length>118){a.add(p.toByteArray());p.reset();}p.write(b,0,b.length);n+=b.length;}if(p.size()>0||a.isEmpty())a.add(p.toByteArray());return a;}
 @Override public void onDestroy(){active=false;if(worker!=null)worker.interrupt();BluetoothGatt x=g;if(x!=null)try{x.disconnect();}catch(Exception ignored){}stopForeground(STOP_FOREGROUND_REMOVE);if(!status.startsWith("Ошибка")&&!status.equals("Bluetooth отключён"))status="Не подключено";super.onDestroy();}
}
