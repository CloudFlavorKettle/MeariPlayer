/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import android.os.Parcel;
import android.os.Parcelable;
import java.io.Serializable;
import java.util.ArrayList;
import android.net.Uri;
import android.os.Bundle;

/**
 * 다른 화면(Activity)을 열어 달라는 부탁. 메아리는 같은 앱 안의 화면을 클래스로 가리킨 것만
 * 열 수 있다.
 */
public class Intent implements Parcelable {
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
        targetPackage = other.targetPackage;
        categories = other.categories == null ? null
                : new java.util.HashSet<String>(other.categories);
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

    public String getScheme() {
        return getData() != null ? getData().getScheme() : null;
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

    public String resolveType(Context context) {
        return getType();
    }

    public String resolveType(ContentResolver resolver) {
        return getType();
    }

    public String resolveTypeIfNeeded(ContentResolver resolver) {
        return getType();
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
        if (categories == null) {
            categories = new java.util.HashSet<String>();
        }
        categories.add(category);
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

    public void removeExtra(String name) {
        if (extras != null) {
            extras.remove(name);
        }
    }

    /** 이 부탁을 들어줄 화면. 같은 앱의 클래스를 가리킨 것만 찾는다 (다른 앱은 없다). */
    public android.content.ComponentName resolveActivity(android.content.pm.PackageManager pm) {
        return targetClass() == null ? null : getComponent();
    }

    public boolean hasExtra(String name) {
        return extras != null && extras.containsKey(name);
    }

    public Intent replaceExtras(Bundle more) {
        Bundle old = getExtras();
        if (old != null) {
            Object[] keys = old.keySet().toArray();
            for (int i = 0; i < keys.length; i++) {
                removeExtra((String) keys[i]);
            }
        }
        return more == null ? this : putExtras(more);
    }

    public Intent replaceExtras(Intent src) {
        return replaceExtras(src == null ? null : src.getExtras());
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
    private java.util.HashSet<String> categories;

    /** 가리키는 부품(꾸러미와 클래스 이름). 이 앱의 클래스면 그 클래스로 이어 둔다. */
    public Intent setComponent(ComponentName component) {
        target = null;
        if (component != null) {
            setClassName(component.getPackageName(), component.getClassName());
        }
        return this;
    }

    public ComponentName getComponent() {
        return target == null ? null
                : new ComponentName(dev.meari.android.Host.packageName(), target.getName());
    }

    public Intent setClassName(String packageName, String className) {
        try {
            target = Class.forName(className);
        } catch (ClassNotFoundException e) {
            target = null;
            dev.meari.android.Host.notice("Intent.setClassName (이 앱에 없는 클래스: " + className + ")");
        }
        return this;
    }

    public Intent setClassName(Context packageContext, String className) {
        return setClassName((String) null, className);
    }

    public java.util.Set<String> getCategories() {
        return categories;
    }

    public boolean hasCategory(String category) {
        return categories != null && categories.contains(category);
    }

    public void removeCategory(String category) {
        if (categories != null) {
            categories.remove(category);
        }
    }

    private static boolean same(Object a, Object b) {
        return a == null ? b == null : a.equals(b);
    }

    /** 덧붙인 값(extras)을 빼고 같은 부탁인가. */
    public boolean filterEquals(Intent other) {
        return other != null && same(action, other.action)
                && same(data == null ? null : data.toString(),
                        other.data == null ? null : other.data.toString())
                && same(type, other.type) && target == other.target
                && same(targetPackage, other.targetPackage)
                && same(categories, other.categories);
    }

    public int filterHashCode() {
        int code = action == null ? 0 : action.hashCode();
        if (target != null) {
            code += target.getName().hashCode();
        }
        return code;
    }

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

    // 아래 것들은 폰에서는 적어서 보내지만 메아리에서는 객체를 그대로 쥔다.

    public Intent putExtra(String name, Parcelable value) {
        extras().putParcelable(name, value);
        return this;
    }

    public <T extends Parcelable> T getParcelableExtra(String name) {
        return extras == null ? null : extras.<T>getParcelable(name);
    }

    public <T> T getParcelableExtra(String name, Class<T> type) {
        return extras == null ? null : extras.getParcelable(name, type);
    }

    public Intent putExtra(String name, Parcelable[] value) {
        extras().putParcelableArray(name, value);
        return this;
    }

    public Parcelable[] getParcelableArrayExtra(String name) {
        return extras == null ? null : extras.getParcelableArray(name);
    }

    public Intent putParcelableArrayListExtra(String name, ArrayList<? extends Parcelable> value) {
        extras().putParcelableArrayList(name, value);
        return this;
    }

    public <T extends Parcelable> ArrayList<T> getParcelableArrayListExtra(String name) {
        return extras == null ? null : extras.<T>getParcelableArrayList(name);
    }

    public Intent putExtra(String name, Serializable value) {
        extras().putSerializable(name, value);
        return this;
    }

    public Serializable getSerializableExtra(String name) {
        return extras == null ? null : extras.getSerializable(name);
    }

    public Intent putExtra(String name, Bundle value) {
        extras().putBundle(name, value);
        return this;
    }

    public Bundle getBundleExtra(String name) {
        return extras == null ? null : extras.getBundle(name);
    }

    public Intent putExtra(String name, CharSequence value) {
        extras().putCharSequence(name, value);
        return this;
    }

    public CharSequence getCharSequenceExtra(String name) {
        return extras == null ? null : extras.getCharSequence(name);
    }

    public Intent putStringArrayListExtra(String name, ArrayList<String> value) {
        extras().putStringArrayList(name, value);
        return this;
    }

    public ArrayList<String> getStringArrayListExtra(String name) {
        return extras == null ? null : extras.getStringArrayList(name);
    }

    public Intent putExtra(String name, int[] value) {
        extras().putIntArray(name, value);
        return this;
    }

    public int[] getIntArrayExtra(String name) {
        return extras == null ? null : extras.getIntArray(name);
    }

    public Intent putExtra(String name, long[] value) {
        extras().putLongArray(name, value);
        return this;
    }

    public long[] getLongArrayExtra(String name) {
        return extras == null ? null : extras.getLongArray(name);
    }

    public Intent putExtra(String name, float[] value) {
        extras().putFloatArray(name, value);
        return this;
    }

    public float[] getFloatArrayExtra(String name) {
        return extras == null ? null : extras.getFloatArray(name);
    }

    public Intent putExtra(String name, boolean[] value) {
        extras().putBooleanArray(name, value);
        return this;
    }

    public boolean[] getBooleanArrayExtra(String name) {
        return extras == null ? null : extras.getBooleanArray(name);
    }

    public Intent putExtra(String name, byte[] value) {
        extras().putByteArray(name, value);
        return this;
    }

    public byte[] getByteArrayExtra(String name) {
        return extras == null ? null : extras.getByteArray(name);
    }

    public int describeContents() {
        return 0;
    }

    public void writeToParcel(Parcel dest, int flags) {
        dest.writeValue(this);
    }
}
