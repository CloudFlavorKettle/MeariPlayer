/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.appwidget;

import android.content.ComponentName;
import android.content.Context;
import android.os.Bundle;
import android.widget.RemoteViews;

/** 홈 화면 위젯을 맡는 곳. 메아리에는 홈 화면이 없어서 놓인 위젯이 하나도 없다. */
public class AppWidgetManager {
    public static final String ACTION_APPWIDGET_UPDATE = "android.appwidget.action.APPWIDGET_UPDATE";
    public static final String EXTRA_APPWIDGET_ID = "appWidgetId";
    public static final String EXTRA_APPWIDGET_IDS = "appWidgetIds";
    public static final int INVALID_APPWIDGET_ID = 0;

    private static AppWidgetManager instance;

    public static AppWidgetManager getInstance(Context context) {
        if (instance == null) {
            instance = new AppWidgetManager();
        }
        return instance;
    }

    public int[] getAppWidgetIds(ComponentName provider) {
        return new int[0];
    }

    public void updateAppWidget(int[] appWidgetIds, RemoteViews views) {
    }

    public void updateAppWidget(int appWidgetId, RemoteViews views) {
    }

    public void updateAppWidget(ComponentName provider, RemoteViews views) {
    }

    public void partiallyUpdateAppWidget(int appWidgetId, RemoteViews views) {
    }

    public void notifyAppWidgetViewDataChanged(int[] appWidgetIds, int viewId) {
    }

    public void notifyAppWidgetViewDataChanged(int appWidgetId, int viewId) {
    }

    public Bundle getAppWidgetOptions(int appWidgetId) {
        return new Bundle();
    }

    public boolean isRequestPinAppWidgetSupported() {
        return false;
    }
}
