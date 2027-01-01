package dev.meari.widgets;

import android.app.Application;

/** 앱 전체에 하나 있는 객체. 첫 화면보다 먼저 onCreate가 불리는지 본다. */
public class WidgetsApp extends Application {
    static String greeting = "";

    @Override
    public void onCreate() {
        super.onCreate();
        greeting = "앱 준비됨";
    }
}
