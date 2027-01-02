/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.app;

import android.content.ComponentName;
import android.content.Intent;
import android.content.IntentSender;
import android.content.res.Resources;
import android.database.Cursor;
import android.net.Uri;
import android.os.Bundle;
import android.os.PersistableBundle;
import android.view.View;
import android.view.ViewGroup;
import dev.meari.android.Host;
import java.io.FileDescriptor;
import java.io.PrintWriter;

/**
 * 런타임이 Rust로 구현한 Activity에 덧붙이는 메서드들 (`Runtime::graft`). 화면이 넘어갈 때의
 * 움직임, 위로 가기(앱 안의 부모 화면), 다른 앱이 부른 것인지 묻기 같은 것은 메아리에 없어서
 * 받기만 하거나 "없다"고 답한다.
 */
public final class ActivityMore {
    private ActivityMore() {
    }

    public static void startActivityForResult(Activity a, Intent intent, int requestCode, Bundle options) {
        a.startActivityForResult(intent, requestCode);
    }

    public static void startActivities(Activity a, Intent[] intents) {
        for (int i = 0; i < intents.length; i++) {
            a.startActivity(intents[i]);
        }
    }

    public static void startActivities(Activity a, Intent[] intents, Bundle options) {
        startActivities(a, intents);
    }

    public static void startIntentSenderForResult(Activity a, IntentSender intent, int requestCode,
            Intent fillInIntent, int flagsMask, int flagsValues, int extraFlags)
            throws IntentSender.SendIntentException {
        Host.notice("Activity.startIntentSenderForResult (다른 앱을 여는 것은 없음)");
    }

    public static void startIntentSenderForResult(Activity a, IntentSender intent, int requestCode,
            Intent fillInIntent, int flagsMask, int flagsValues, int extraFlags, Bundle options)
            throws IntentSender.SendIntentException {
        Host.notice("Activity.startIntentSenderForResult (다른 앱을 여는 것은 없음)");
    }

    public static void finishAfterTransition(Activity a) { a.finish(); }
    public static void finishActivity(Activity a, int requestCode) { }
    public static void finishAffinity(Activity a) { a.finish(); }
    public static void postponeEnterTransition(Activity a) { }
    public static void startPostponedEnterTransition(Activity a) { }
    public static void setEnterSharedElementCallback(Activity a, SharedElementCallback callback) { }
    public static void setExitSharedElementCallback(Activity a, SharedElementCallback callback) { }
    public static void reportFullyDrawn(Activity a) { }

    // 위로 가기: 매니페스트에 적힌 부모 화면을 읽지 않는다. 부모가 없다고 답한다.
    public static Intent getParentActivityIntent(Activity a) { return null; }
    public static boolean shouldUpRecreateTask(Activity a, Intent targetIntent) { return false; }
    public static boolean navigateUpTo(Activity a, Intent upIntent) {
        a.finish();
        return true;
    }
    public static boolean onNavigateUp(Activity a) { return false; }

    // 누가 이 화면을 열었는지: 메아리에는 다른 앱이 없다.
    public static ComponentName getCallingActivity(Activity a) { return null; }
    public static String getCallingPackage(Activity a) { return null; }
    public static Uri getReferrer(Activity a) { return null; }

    public static String getLocalClassName(Activity a) {
        String name = a.getClass().getName();
        String pkg = a.getPackageName();
        return name.startsWith(pkg + ".") ? name.substring(pkg.length() + 1) : name;
    }

    public static void addContentView(Activity a, View view, ViewGroup.LayoutParams params) {
        ViewGroup content = (ViewGroup) a.findViewById(android.R.id.content);
        content.addView(view, params);
    }

    public static void onTitleChanged(Activity a, CharSequence title, int color) { }
    public static void onTrimMemory(Activity a, int level) { }
    public static void onUserLeaveHint(Activity a) { }
    public static void onUserInteraction(Activity a) { }
    public static void onApplyThemeResource(Activity a, Resources.Theme theme, int resid, boolean first) {
        theme.applyStyle(resid, true);
    }
    public static void onSaveInstanceState(Activity a, Bundle outState, PersistableBundle outPersistentState) { }
    public static void dump(Activity a, String prefix, FileDescriptor fd, PrintWriter writer, String[] args) { }
    public static void setDefaultKeyMode(Activity a, int mode) { }
    public static void setTaskDescription(Activity a, ActivityManager.TaskDescription taskDescription) { }
    public static void setMediaController(Activity a, android.media.session.MediaController controller) { }
    public static android.media.session.MediaController getMediaController(Activity a) { return null; }
    public static void setActionBar(Activity a, android.widget.Toolbar toolbar) {
        Host.notice("Activity.setActionBar (앱이 준 띠를 액션 바로 쓰지 않음)");
    }

    /** 메아리에는 다른 앱의 자료가 없다: 찾으면 자료 창구가 답하는 대로다. */
    public static Cursor managedQuery(Activity a, Uri uri, String[] projection, String selection,
            String[] selectionArgs, String sortOrder) {
        return a.getContentResolver().query(uri, projection, selection, selectionArgs, sortOrder);
    }

    /** 이 화면만 지켜보는 것 (새 API). 앱 전체에 걸되 이 화면의 일만 전한다. */
    public static void registerActivityLifecycleCallbacks(final Activity a,
            final Application.ActivityLifecycleCallbacks callback) {
        dev.meari.android.AppHooks.addFor(a, callback);
    }

    public static void unregisterActivityLifecycleCallbacks(Activity a,
            Application.ActivityLifecycleCallbacks callback) {
        dev.meari.android.AppHooks.removeFor(a, callback);
    }
}
