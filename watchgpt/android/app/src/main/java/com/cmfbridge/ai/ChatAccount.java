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
 static final String ROUTER="https://openrouter.ai/api/v1/chat/completions";
 static final String[] FREE_IDS={"particle-ai/particle-1-20261027:free","openrouter/free"},FREE_NAMES={"Particle-1 (на базе DeepSeek, бесплатно)","Автовыбор бесплатной модели"};
 static final String[] PAID_IDS={"deepseek-flash","deepseek-v4-pro"},PAID_NAMES={"DeepSeek Flash (платно)","DeepSeek V4 Pro (платно)"};
 static volatile boolean freeMode=true;
 static volatile String status="Веб-режим · вход на сайте DeepSeek";
 static volatile String model=FREE_IDS[0], key=null;
 static volatile boolean busy=false,encryptedDns=false;
 static volatile String[] modelIds=FREE_IDS,modelNames=FREE_NAMES;
 static final ArrayList<JSONObject> history=new ArrayList<>();
 static final okhttp3.OkHttpClient SYSTEM_HTTP=new okhttp3.OkHttpClient.Builder().connectTimeout(15,TimeUnit.SECONDS).readTimeout(90,TimeUnit.SECONDS).followRedirects(false).followSslRedirects(false).retryOnConnectionFailure(false).build();
 static volatile okhttp3.OkHttpClient fallbackHttp;
 static synchronized okhttp3.OkHttpClient client() throws Exception {
  if(!encryptedDns)return SYSTEM_HTTP;
  if(fallbackHttp==null){
   okhttp3.dnsoverhttps.DnsOverHttps doh=new okhttp3.dnsoverhttps.DnsOverHttps.Builder().client(SYSTEM_HTTP).url(okhttp3.HttpUrl.get("https://cloudflare-dns.com/dns-query")).bootstrapDnsHosts(Arrays.asList(InetAddress.getByAddress(new byte[]{1,1,1,1}),InetAddress.getByAddress(new byte[]{1,0,0,1}))).build();
   fallbackHttp=SYSTEM_HTTP.newBuilder().dns(host->{try{return okhttp3.Dns.SYSTEM.lookup(host);}catch(UnknownHostException e){if(!host.equals("api.deepseek.com")&&!host.equals("chat.deepseek.com")&&!host.equals("openrouter.ai"))throw e;return doh.lookup(host);}}).build();
  }return fallbackHttp;
 }
 static String safe(Exception e){if(e instanceof UnknownHostException)return "DNS: сервер не найден";if(e instanceof ConnectException)return "Нет соединения";if(e instanceof javax.net.ssl.SSLException)return "Ошибка HTTPS";if(e instanceof SocketTimeoutException)return "Превышено время ожидания";String s=e.getMessage();if("Empty answer".equals(s))return "Модель вернула пустой ответ. Повтори запрос или выбери другую бесплатную модель";if(s!=null&&s.matches("HTTP [0-9]{3}")){if(s.equals("HTTP 401"))return "API: неверный ключ";if(s.equals("HTTP 402"))return "API: недостаточно средств или ограничение аккаунта";if(s.equals("HTTP 429"))return "Лимит запросов исчерпан или модель перегружена";if(s.equals("HTTP 404"))return "Модель недоступна. Выбери другую в настройках";return s;}return e.getClass().getSimpleName();}
 static String networkTest(){StringBuilder s=new StringBuilder();for(String host:new String[]{"chat.deepseek.com","api.deepseek.com","openrouter.ai"}){if(s.length()>0)s.append('\n');s.append(host).append(": ");try(okhttp3.Response r=client().newCall(new okhttp3.Request.Builder().url("https://"+host+"/").build()).execute()){s.append("HTTPS OK (HTTP ").append(r.code()).append(')');}catch(Exception e){s.append(safe(e));}}return s.toString();}
 static SecretKey secret() throws Exception {KeyStore ks=KeyStore.getInstance("AndroidKeyStore");ks.load(null);if(ks.containsAlias(ALIAS))return (SecretKey)ks.getKey(ALIAS,null);KeyGenerator g=KeyGenerator.getInstance("AES","AndroidKeyStore");g.init(new KeyGenParameterSpec.Builder(ALIAS,KeyProperties.PURPOSE_ENCRYPT|KeyProperties.PURPOSE_DECRYPT).setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build());return g.generateKey();}
 static SharedPreferences prefs(Context c){return c.getSharedPreferences("deepseek_watch",Context.MODE_PRIVATE);}
 static synchronized void select(Context c,boolean free,String k){freeMode=free;key=k;history.clear();model=free?FREE_IDS[0]:PAID_IDS[0];modelNames=free?FREE_NAMES:PAID_NAMES;modelIds=free?FREE_IDS:PAID_IDS;status=k==null?"Веб-режим · ключ не выбран":free?"OpenRouter · только бесплатные модели":"DeepSeek API · платные запросы";prefs(c).edit().putString("provider",free?"free":"paid").apply();}
 static String readKey(Context c,boolean free)throws Exception {String d=prefs(c).getString(free?"router_api":"api",null);if(d==null)return null;String[] p=d.split("\\.");Cipher x=Cipher.getInstance("AES/GCM/NoPadding");x.init(Cipher.DECRYPT_MODE,secret(),new GCMParameterSpec(128,Base64.decode(p[0],Base64.NO_WRAP)));String k=new String(x.doFinal(Base64.decode(p[1],Base64.NO_WRAP)),StandardCharsets.UTF_8);if(free&&!k.startsWith("sk-or-v1-"))return null;if(!free&&k.startsWith("sk-or-v1-"))return null;return k;}
 static void restore(Context c){boolean free=!"paid".equals(prefs(c).getString("provider","free"));try{select(c,free,readKey(c,free));}catch(Exception e){select(c,free,null);status="Не удалось прочитать ключ · настрой его повторно";}}
 static boolean ready(){return true;}
 static boolean apiReady(){return key!=null&&!key.isEmpty();}
 static void login(Activity a){a.startActivity(new Intent(Intent.ACTION_VIEW,Uri.parse("https://chat.deepseek.com/")));}
 static void keyDialog(Activity a,boolean free){if(busy||BridgeService.running)return;
 EditText input=new EditText(a);input.setSingleLine(true);input.setInputType(InputType.TYPE_CLASS_TEXT|InputType.TYPE_TEXT_VARIATION_PASSWORD);input.setHint(free?"sk-or-v1-…":"Личный ключ DeepSeek");
 new AlertDialog.Builder(a).setTitle(free?"OpenRouter · бесплатный режим":"DeepSeek · платный режим").setMessage(free?"Только бесплатные модели, с ограничениями сервиса. Вопросы передаются OpenRouter. Ключ остаётся на телефоне.":"Запросы оплачиваются с баланса DeepSeek API.").setView(input).setNegativeButton("Отмена",null).setNeutralButton("Создать ключ",(d,i)->a.startActivity(new Intent(Intent.ACTION_VIEW,Uri.parse(free?"https://openrouter.ai/keys":"https://platform.deepseek.com/api_keys")))).setPositiveButton("Сохранить",(d,i)->{String k=input.getText().toString().trim();try{if(k.isEmpty())k=readKey(a,free);if(k==null||k.isEmpty()||(free&&!k.startsWith("sk-or-v1-"))||(!free&&k.startsWith("sk-or-v1-"))){Toast.makeText(a,"Нужен ключ выбранного сервиса",Toast.LENGTH_LONG).show();return;}Cipher x=Cipher.getInstance("AES/GCM/NoPadding");x.init(Cipher.ENCRYPT_MODE,secret());String v=Base64.encodeToString(x.getIV(),Base64.NO_WRAP)+"."+Base64.encodeToString(x.doFinal(k.getBytes(StandardCharsets.UTF_8)),Base64.NO_WRAP);if(!prefs(a).edit().putString(free?"router_api":"api",v).commit())throw new IOException();select(a,free,k);}catch(Exception e){status="Не удалось сохранить ключ";}}).show();}
 static synchronized void clear(Context c){prefs(c).edit().remove("router_api").remove("api").apply();select(c,true,null);}
 static synchronized String ask(Context c,String q)throws Exception {if(!apiReady())throw new IOException("API not configured");if(q.matches("(?s).*sk-or-v1-[A-Za-z0-9_-]{20,}.*"))throw new IOException("Credential in question");String auth=key;boolean free=freeMode;String chosen=model;if(free&&!Arrays.asList(FREE_IDS).contains(chosen))throw new IOException("Free model required");if(!free&&!Arrays.asList(PAID_IDS).contains(chosen))throw new IOException("DeepSeek model required");JSONArray messages=new JSONArray().put(new JSONObject().put("role","system").put("content","Answer concisely in the user's language, plain text, maximum 80 words for a small watch."));for(JSONObject m:history)messages.put(m);JSONObject user=new JSONObject().put("role","user").put("content",q);messages.put(user);JSONObject body=new JSONObject().put("model",chosen).put("messages",messages).put("stream",false).put("max_tokens",1024);if(!free)body.put("thinking",new JSONObject().put("type","disabled"));okhttp3.Request request=new okhttp3.Request.Builder().url(free?ROUTER:API).header("Authorization","Bearer "+auth).post(okhttp3.RequestBody.create(body.toString(),okhttp3.MediaType.parse("application/json"))).build();String answer;try(okhttp3.Response r=client().newCall(request).execute()){if(r.code()!=200)throw new IOException("HTTP "+r.code());if(r.body()==null)throw new IOException("Empty response");JSONObject j=new JSONObject(r.body().string());JSONObject msg=j.getJSONArray("choices").getJSONObject(0).getJSONObject("message");answer=msg.isNull("content")?"":msg.optString("content","");if(answer.trim().isEmpty()||answer.trim().equalsIgnoreCase("null"))throw new IOException("Empty answer");}history.add(user);history.add(new JSONObject().put("role","assistant").put("content",answer));while(history.size()>12){history.remove(0);history.remove(0);}return answer;}
}
