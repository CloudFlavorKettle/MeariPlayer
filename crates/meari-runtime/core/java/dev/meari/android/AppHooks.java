/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.app.Activity;
import android.app.Application;
import android.os.Bundle;
import java.util.ArrayList;

/** 앱 전체에 걸어 둔 것들: 화면의 생명주기를 지켜보는 것. 런타임이 부른다. */
public final class AppHooks {
    private static final ArrayList<Application.ActivityLifecycleCallbacks> lifecycle =
            new ArrayList<Application.ActivityLifecycleCallbacks>();
    private static final ArrayList<Object> components = new ArrayList<Object>();

    private AppHooks() {
    }

    public static void add(Object callbacks) {
        if (callbacks instanceof Application.ActivityLifecycleCallbacks
                && !lifecycle.contains(callbacks)) {
            lifecycle.add((Application.ActivityLifecycleCallbacks) callbacks);
        }
    }

    public static void remove(Object callbacks) {
        lifecycle.remove(callbacks);
    }

    public static void addComponent(Object callbacks) {
        if (callbacks != null && !components.contains(callbacks)) {
            components.add(callbacks);
        }
    }

    public static void removeComponent(Object callbacks) {
        components.remove(callbacks);
    }

    // 화면 하나만 지켜보는 것들: (화면, 지켜보는 것)의 쌍.
    private static final ArrayList<Object[]> perActivity = new ArrayList<Object[]>();

    public static void addFor(Activity activity, Application.ActivityLifecycleCallbacks callbacks) {
        perActivity.add(new Object[] {activity, callbacks});
    }

    public static void removeFor(Activity activity, Application.ActivityLifecycleCallbacks callbacks) {
        for (int i = perActivity.size() - 1; i >= 0; i--) {
            Object[] pair = perActivity.get(i);
            if (pair[0] == activity && pair[1] == callbacks) {
                perActivity.remove(i);
            }
        }
    }

    /** what: 0 만들어짐, 1 시작, 2 다시 보임, 3 가려짐, 4 멈춤, 5 없어짐. */
    public static void dispatch(Activity activity, int what) {
        if (lifecycle.isEmpty() && perActivity.isEmpty()) {
            return;
        }
        ArrayList<Object> told = new ArrayList<Object>(lifecycle);
        for (int i = 0; i < perActivity.size(); i++) {
            Object[] pair = perActivity.get(i);
            if (pair[0] == activity) {
                told.add(pair[1]);
            }
        }
        if (what == 5) {
            for (int i = perActivity.size() - 1; i >= 0; i--) {
                if (perActivity.get(i)[0] == activity) {
                    perActivity.remove(i);
                }
            }
        }
        Object[] all = told.toArray();
        // 내려가는 쪽은 폰에서처럼 나중에 맡긴 것부터 부른다.
        boolean down = what >= 3;
        for (int n = 0; n < all.length; n++) {
            Application.ActivityLifecycleCallbacks each =
                    (Application.ActivityLifecycleCallbacks) all[down ? all.length - 1 - n : n];
            switch (what) {
                case 0:
                    each.onActivityCreated(activity, (Bundle) null);
                    break;
                case 1:
                    each.onActivityStarted(activity);
                    break;
                case 2:
                    each.onActivityResumed(activity);
                    break;
                case 3:
                    each.onActivityPaused(activity);
                    break;
                case 4:
                    each.onActivityStopped(activity);
                    break;
                default:
                    each.onActivityDestroyed(activity);
                    break;
            }
        }
    }
}
