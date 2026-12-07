package com.cmfbridge.ai;

import android.app.*;
import android.content.*;
import android.net.Uri;
import android.security.keystore.*;
import android.util.Base64;
import android.text.InputType;
import android.widget.*;
import java.io.*;
import java.net.*;
import java.nio.charset.StandardCharsets;
import java.security.KeyStore;
import java.util.*;
import java.util.concurrent.TimeUnit;
import javax.crypto.*;
import javax.crypto.spec.GCMParameterSpec;
import org.json.*;

final class ChatAccount {
 static final String API="https://api.deepseek.com/chat/completions", ALIAS="deepseekwatch.local.v1";
 static volatile String status="Веб-режим · вход на сайте DeepSeek";
 static volatile String model="deepseek-flash", key=null;
 static volatile boolean busy=false,encryptedDns=false;
 static final String[] modelIds={"deepseek-flash","deepseek-v4-pro"},modelNames={"DeepSeek Flash","DeepSeek V4 Pro"};
 static final ArrayList<JSONObject> history=new ArrayList<>();
 static final okhttp3.OkHttpClient SYSTEM_HTTP=new okhttp3.OkHttpClient.Builder().connectTimeout(15,TimeUnit.SECONDS).readTimeout(90,TimeUnit.SECONDS).followRedirects(false).followSslRedirects(false).retryOnConnectionFailure(false).build();
 static volatile okhttp3.OkHttpClient fallbackHttp;
 static synchronized okhttp3.OkHttpClient client() throws Exception {
  if(!encryptedDns)return SYSTEM_HTTP;
  if(fallbackHttp==null){
   okhttp3.dnsoverhttps.DnsOverHttps doh=new okhttp3.dnsoverhttps.DnsOverHttps.Builder().client(SYSTEM_HTTP).url(okhttp3.HttpUrl.get("https://cloudflare-dns.com/dns-query")).bootstrapDnsHosts(Arrays.asList(InetAddress.getByAddress(new byte[]{1,1,1,1}),InetAddress.getByAddress(new byte[]{1,0,0,1}))).build();
   fallbackHttp=SYSTEM_HTTP.newBuilder().dns(host->{try{return okhttp3.Dns.SYSTEM.lookup(host);}catch(UnknownHostException e){if(!host.equals("api.deepseek.com")&&!host.equals("chat.deepseek.com"))throw e;return doh.lookup(host);}}).build();
  }return fallbackHttp;
 }
 static String safe(Exception e){if(e instanceof UnknownHostException)return "DNS: сервер не найден";if(e instanceof ConnectException)return "Нет соединения";if(e instanceof javax.net.ssl.SSLException)return "Ошибка HTTPS";if(e instanceof SocketTimeoutException)return "Превышено время ожидания";String s=e.getMessage();if(s!=null&&s.matches("HTTP [0-9]{3}")){if(s.equals("HTTP 401"))return "API: неверный ключ";if(s.equals("HTTP 402"))return "API: недостаточно средств";return s;}return e.getClass().getSimpleName();}
 static String networkTest(){StringBuilder s=new StringBuilder();for(String host:new String[]{"chat.deepseek.com","api.deepseek.com"}){if(s.length()>0)s.append('\n');s.append(host).append(": ");try(okhttp3.Response r=client().newCall(new okhttp3.Request.Builder().url("https://"+host+"/").build()).execute()){s.append("HTTPS OK (HTTP ").append(r.code()).append(')');}catch(Exception e){s.append(safe(e));}}return s.toString();}
 static SecretKey secret() throws Exception {KeyStore ks=KeyStore.getInstance("AndroidKeyStore");ks.load(null);if(ks.containsAlias(ALIAS))return (SecretKey)ks.getKey(ALIAS,null);KeyGenerator g=KeyGenerator.getInstance("AES","AndroidKeyStore");g.init(new KeyGenParameterSpec.Builder(ALIAS,KeyProperties.PURPOSE_ENCRYPT|KeyProperties.PURPOSE_DECRYPT).setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build());return g.generateKey();}
 static SharedPreferences prefs(Context c){return c.getSharedPreferences("deepseek_watch",Context.MODE_PRIVATE);}
 static void restore(Context c){try{String d=prefs(c).getString("api",null);if(d!=null){String[] p=d.split("\\.");Cipher x=Cipher.getInstance("AES/GCM/NoPadding");x.init(Cipher.DECRYPT_MODE,secret(),new GCMParameterSpec(128,Base64.decode(p[0],Base64.NO_WRAP)));key=new String(x.doFinal(Base64.decode(p[1],Base64.NO_WRAP)),StandardCharsets.UTF_8);status="API-ключ сохранён · запросы платные";}}catch(Exception e){key=null;status="Не удалось прочитать ключ · веб-режим";}}
 static boolean ready(){return true;}
 static boolean apiReady(){return key!=null&&!key.isEmpty();}
 static void login(Activity a){a.startActivity(new Intent(Intent.ACTION_VIEW,Uri.parse("https://chat.deepseek.com/")));status=apiReady()?"API-ключ сохранён · сайт открыт":"Веб-режим · авторизация только в браузере";}
 static void keyDialog(Activity a){if(busy||BridgeService.running)return;EditText input=new EditText(a);input.setSingleLine(true);input.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD);input.setHint("Личный ключ DeepSeek");
 new AlertDialog.Builder(a).setTitle("API · необязательно").setMessage("Платные запросы через API. Ключ хранится на телефоне, не передаётся часам. Для обычного аккаунта используй веб-режим.").setView(input).setNegativeButton("Отмена",null).setNeutralButton("Создать ключ",(d,i)->a.startActivity(new Intent(Intent.ACTION_VIEW,Uri.parse("https://platform.deepseek.com/api_keys")))).setPositiveButton("Сохранить",(d,i)->{String k=input.getText().toString().trim();if(k.isEmpty())return;try{Cipher x=Cipher.getInstance("AES/GCM/NoPadding");x.init(Cipher.ENCRYPT_MODE,secret());String v=Base64.encodeToString(x.getIV(),Base64.NO_WRAP)+"."+Base64.encodeToString(x.doFinal(k.getBytes(StandardCharsets.UTF_8)),Base64.NO_WRAP);if(!prefs(a).edit().putString("api",v).commit())throw new IOException();key=k;status="API-ключ сохранён · запросы платные";}catch(Exception e){status="Не удалось сохранить ключ";}}).show();}
 static synchronized void clear(Context c){key=null;history.clear();prefs(c).edit().remove("api").apply();status="Веб-режим · вход на сайте DeepSeek";}
 static synchronized String ask(Context c,String q)throws Exception {if(!apiReady())throw new IOException("API not configured");String auth=key;JSONArray messages=new JSONArray().put(new JSONObject().put("role","system").put("content","Answer concisely in the user's language, plain text, maximum 80 words for a small watch."));for(JSONObject m:history)messages.put(m);JSONObject user=new JSONObject().put("role","user").put("content",q);messages.put(user);JSONObject body=new JSONObject().put("model",model).put("messages",messages).put("stream",false).put("max_tokens",1024).put("thinking",new JSONObject().put("type","disabled"));okhttp3.Request request=new okhttp3.Request.Builder().url(API).header("Authorization","Bearer "+auth).post(okhttp3.RequestBody.create(body.toString(),okhttp3.MediaType.parse("application/json"))).build();String answer;try(okhttp3.Response r=client().newCall(request).execute()){if(r.code()!=200)throw new IOException("HTTP "+r.code());if(r.body()==null)throw new IOException("Empty response");JSONObject j=new JSONObject(r.body().string());answer=j.getJSONArray("choices").getJSONObject(0).getJSONObject("message").getString("content");if(answer.trim().isEmpty())throw new IOException("Empty answer");}history.add(user);history.add(new JSONObject().put("role","assistant").put("content",answer));while(history.size()>12){history.remove(0);history.remove(0);}return answer;}
}
