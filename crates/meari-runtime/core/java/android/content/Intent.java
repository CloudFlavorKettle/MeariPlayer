/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import android.net.Uri;
import android.os.Bundle;

/**
 * 다른 화면(Activity)을 열어 달라는 부탁. 메아리는 같은 앱 안의 화면을 클래스로 가리킨 것만
 * 열 수 있다.
 */
public class Intent {
    public static final String ACTION_MAIN = "android.intent.action.MAIN";
    public static final String ACTION_VIEW = "android.intent.action.VIEW";
    public static final String ACTION_SEND = "android.intent.action.SEND";
    public static final String ACTION_GET_CONTENT = "android.intent.action.GET_CONTENT";
    public static final String ACTION_PICK = "android.intent.action.PICK";
    public static final String CATEGORY_LAUNCHER = "android.intent.category.LAUNCHER";
    public static final String EXTRA_TEXT = "android.intent.extra.TEXT";
    public static final String EXTRA_SUBJECT = "android.intent.extra.SUBJECT";
    public static final int FLAG_ACTIVITY_NEW_TASK = 0x10000000;

    /**
     * 어느 앱으로 열지 고르게 하는 화면을 거치는 Intent. 메아리에는 다른 앱이 없어서
     * 원래의 Intent를 그대로 돌려준다 (열려고 하면 알림만 남는다).
     */
    public static Intent createChooser(Intent target, CharSequence title) {
        return target;
    }
    public static final int FLAG_ACTIVITY_CLEAR_TOP = 0x04000000;

    private String action;
    private Uri data;
    private String type;
    private Class<?> target;
    private int flags;
    private Bundle extras;

    public Intent() {
    }

    public Intent(Intent other) {
        action = other.action;
        data = other.data;
        type = other.type;
        target = other.target;
        flags = other.flags;
        extras = other.extras == null ? null : new Bundle(other.extras);
    }

    public Intent(String action) {
        this.action = action;
    }

    public Intent(String action, Uri data) {
        this.action = action;
        this.data = data;
    }

    public Intent(Context context, Class<?> target) {
        this.target = target;
    }

    /** 런타임이 부른다: 열려는 화면의 클래스. 클래스로 가리키지 않았으면 null. */
    public final Class<?> targetClass() {
        return target;
    }

    public Intent setClass(Context context, Class<?> target) {
        this.target = target;
        return this;
    }

    public String getAction() {
        return action;
    }

    public Intent setAction(String action) {
        this.action = action;
        return this;
    }

    public Uri getData() {
        return data;
    }

    public String getDataString() {
        return data == null ? null : data.toString();
    }

    public Intent setData(Uri data) {
        this.data = data;
        return this;
    }

    public String getType() {
        return type;
    }

    public Intent setType(String type) {
        this.type = type;
        return this;
    }

    public Intent setDataAndType(Uri data, String type) {
        this.data = data;
        this.type = type;
        return this;
    }

    public int getFlags() {
        return flags;
    }

    public Intent setFlags(int flags) {
        this.flags = flags;
        return this;
    }

    public Intent addFlags(int flags) {
        this.flags |= flags;
        return this;
    }

    public Intent addCategory(String category) {
        return this;
    }

    public Bundle getExtras() {
        return extras == null ? null : new Bundle(extras);
    }

    private Bundle extras() {
        if (extras == null) {
            extras = new Bundle();
        }
        return extras;
    }

    public boolean hasExtra(String name) {
        return extras != null && extras.containsKey(name);
    }

    public Intent putExtras(Bundle more) {
        extras().putAll(more);
        return this;
    }

    public Intent putExtra(String name, String[] value) {
        extras().putStringArray(name, value);
        return this;
    }

    public String[] getStringArrayExtra(String name) {
        return extras == null ? null : extras.getStringArray(name);
    }

    /** 이 Intent를 받을 앱. 메아리에는 다른 앱이 없어서 기억만 한다. */
    public Intent setPackage(String packageName) {
        targetPackage = packageName;
        return this;
    }

    public String getPackage() {
        return targetPackage;
    }

    private String targetPackage;

    public Intent putExtra(String name, String value) {
        extras().putString(name, value);
        return this;
    }

    public Intent putExtra(String name, int value) {
        extras().putInt(name, value);
        return this;
    }

    public Intent putExtra(String name, long value) {
        extras().putLong(name, value);
        return this;
    }

    public Intent putExtra(String name, boolean value) {
        extras().putBoolean(name, value);
        return this;
    }

    public Intent putExtra(String name, float value) {
        extras().putFloat(name, value);
        return this;
    }

    public Intent putExtra(String name, double value) {
        extras().putDouble(name, value);
        return this;
    }

    public String getStringExtra(String name) {
        return extras == null ? null : extras.getString(name);
    }

    public int getIntExtra(String name, int defaultValue) {
        return extras == null ? defaultValue : extras.getInt(name, defaultValue);
    }

    public long getLongExtra(String name, long defaultValue) {
        return extras == null ? defaultValue : extras.getLong(name, defaultValue);
    }

    public boolean getBooleanExtra(String name, boolean defaultValue) {
        return extras == null ? defaultValue : extras.getBoolean(name, defaultValue);
    }

    public float getFloatExtra(String name, float defaultValue) {
        return extras == null ? defaultValue : extras.getFloat(name, defaultValue);
    }

    public double getDoubleExtra(String name, double defaultValue) {
        return extras == null ? defaultValue : extras.getDouble(name, defaultValue);
    }
}
