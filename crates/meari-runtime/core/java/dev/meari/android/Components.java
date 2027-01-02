/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.app.Service;
import android.content.BroadcastReceiver;
import android.content.ComponentName;
import android.content.Context;
import android.content.Intent;
import android.content.IntentFilter;
import android.content.ServiceConnection;
import android.os.IBinder;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;

/**
 * 화면이 아닌 부품들: 서비스(화면 없이 도는 것)와 방송 받기. 모두 이 앱 안에서만 오간다.
 * 폰에서처럼 부른 쪽이 돌아간 뒤에, 메인 스레드의 다음 차례에 일어난다.
 */
public final class Components {
    /** 떠 있는 서비스들 (클래스 이름 → 객체). */
    private static final HashMap<String, Service> services = new HashMap<String, Service>();
    /** 시작된(startService) 서비스의 클래스 이름. */
    private static final HashSet<String> started = new HashSet<String>();
    /** 이어진 끈들 (끈 → {클래스 이름, 이을 때 쓴 Intent}). */
    private static final HashMap<ServiceConnection, Object[]> bindings =
            new HashMap<ServiceConnection, Object[]>();
    /** 방송을 받겠다고 한 것들 ({받는 것, 거르는 것}). */
    private static final ArrayList<Object[]> receivers = new ArrayList<Object[]>();
    private static int startId;

    private Components() {
    }

    private static Class<?> target(Intent intent, Class<?> kind, String asked) {
        Class<?> cls = intent == null ? null : intent.targetClass();
        if (cls == null || !kind.isAssignableFrom(cls)) {
            Host.notice(asked + " (이 앱의 부품을 클래스로 가리킨 것만 됨)");
            return null;
        }
        return cls;
    }

    private static Service obtain(Class<?> cls) {
        String name = cls.getName();
        Service service = services.get(name);
        if (service == null) {
            service = (Service) Host.newInstance(name);
            services.put(name, service);
            service.onCreate();
        }
        return service;
    }

    public static ComponentName startService(Context context, final Intent intent) {
        final Class<?> cls = target(intent, Service.class, "Context.startService");
        if (cls == null) {
            return null;
        }
        started.add(cls.getName());
        final int id = ++startId;
        Host.postToMain(new Runnable() {
            @Override
            public void run() {
                // 그사이에 멈추라고 했으면 시작하지 않는다.
                if (started.contains(cls.getName())) {
                    obtain(cls).onStartCommand(intent, 0, id);
                }
            }
        }, 0);
        return new ComponentName(context.getPackageName(), cls.getName());
    }

    public static boolean stopService(Context context, Intent intent) {
        Class<?> cls = target(intent, Service.class, "Context.stopService");
        if (cls == null) {
            return false;
        }
        final String name = cls.getName();
        boolean was = started.remove(name);
        Host.postToMain(new Runnable() {
            @Override
            public void run() {
                destroyIfUnused(name);
            }
        }, 0);
        return was;
    }

    public static void stopSelf(Service service) {
        final String name = service.getClass().getName();
        started.remove(name);
        Host.postToMain(new Runnable() {
            @Override
            public void run() {
                destroyIfUnused(name);
            }
        }, 0);
    }

    private static boolean bound(String name) {
        for (Object[] binding : bindings.values()) {
            if (name.equals(binding[0])) {
                return true;
            }
        }
        return false;
    }

    private static void destroyIfUnused(String name) {
        if (started.contains(name) || bound(name)) {
            return;
        }
        Service service = services.remove(name);
        if (service != null) {
            service.stopForeground(true);
            service.onDestroy();
        }
    }

    public static boolean bindService(Context context, final Intent intent,
            final ServiceConnection connection, int flags) {
        final Class<?> cls = target(intent, Service.class, "Context.bindService");
        if (cls == null || connection == null) {
            return false;
        }
        bindings.put(connection, new Object[] {cls.getName(), intent});
        final ComponentName component = new ComponentName(context.getPackageName(), cls.getName());
        Host.postToMain(new Runnable() {
            @Override
            public void run() {
                if (!bindings.containsKey(connection)) {
                    return;
                }
                IBinder binder = obtain(cls).onBind(intent);
                if (binder != null) {
                    connection.onServiceConnected(component, binder);
                }
            }
        }, 0);
        return true;
    }

    public static void unbindService(Context context, ServiceConnection connection) {
        final Object[] binding = bindings.remove(connection);
        if (binding == null) {
            throw new IllegalArgumentException("Service not registered: " + connection);
        }
        final String name = (String) binding[0];
        Host.postToMain(new Runnable() {
            @Override
            public void run() {
                Service service = services.get(name);
                if (service != null && !bound(name)) {
                    service.onUnbind((Intent) binding[1]);
                }
                destroyIfUnused(name);
            }
        }, 0);
    }

    public static Intent registerReceiver(Context context, BroadcastReceiver receiver,
            IntentFilter filter) {
        // 받는 것 없이 부르는 것은 남아 있는 방송(배터리 상태 등)을 묻는 것이다. 그런 것은 없다.
        if (receiver != null && filter != null) {
            receivers.add(new Object[] {receiver, filter});
        }
        return null;
    }

    public static void unregisterReceiver(Context context, BroadcastReceiver receiver) {
        boolean found = false;
        for (int i = receivers.size() - 1; i >= 0; i--) {
            if (receivers.get(i)[0] == receiver) {
                receivers.remove(i);
                found = true;
            }
        }
        if (!found) {
            throw new IllegalArgumentException("Receiver not registered: " + receiver);
        }
    }

    public static void sendBroadcast(final Context context, final Intent intent) {
        if (intent == null) {
            throw new NullPointerException("intent == null");
        }
        Host.postToMain(new Runnable() {
            @Override
            public void run() {
                deliver(context, intent);
            }
        }, 0);
    }

    private static void deliver(Context context, Intent intent) {
        // 클래스로 가리킨 방송: 그 클래스의 받는 것을 새로 만들어 건넨다.
        Class<?> cls = intent.targetClass();
        if (cls != null) {
            if (BroadcastReceiver.class.isAssignableFrom(cls)) {
                ((BroadcastReceiver) Host.newInstance(cls.getName())).onReceive(context, intent);
            } else {
                Host.notice("Context.sendBroadcast (받는 클래스가 BroadcastReceiver가 아님: "
                        + cls.getName() + ")");
            }
            return;
        }
        // 받는 동안 목록이 바뀔 수 있으므로 베껴 두고 돈다.
        Object[][] snapshot = receivers.toArray(new Object[receivers.size()][]);
        int told = 0;
        for (Object[] entry : snapshot) {
            if (((IntentFilter) entry[1]).matchAction(intent.getAction())
                    && receivers.contains(entry)) {
                ((BroadcastReceiver) entry[0]).onReceive(context, intent);
                told++;
            }
        }
        if (told == 0) {
            Host.notice("Context.sendBroadcast (받을 곳이 없음: " + intent.getAction() + ")");
        }
    }

    /** 앱이 끝날 때: 떠 있는 서비스를 모두 끝낸다. */
    public static void shutdown() {
        started.clear();
        bindings.clear();
        Object[] names = services.keySet().toArray();
        for (Object name : names) {
            destroyIfUnused((String) name);
        }
    }
}
