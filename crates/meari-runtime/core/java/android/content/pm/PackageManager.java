/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.pm;

import dev.meari.android.Host;

/** 설치된 앱들에 대해 묻는 곳. 메아리에서는 지금 실행 중인 앱 하나만 안다. */
public class PackageManager {
    public static final int PERMISSION_GRANTED = 0;
    public static final int PERMISSION_DENIED = -1;
    public static final int GET_ACTIVITIES = 1;
    public static final int GET_META_DATA = 128;

    public static class NameNotFoundException extends android.util.AndroidException {
        public NameNotFoundException() {
        }

        public NameNotFoundException(String name) {
            super(name);
        }
    }

    /** 앱을 설치한 곳(스토어). 메아리는 그런 것이 없다. */
    public String getInstallerPackageName(String packageName) {
        return null;
    }

    public static final int COMPONENT_ENABLED_STATE_DEFAULT = 0;
    public static final int COMPONENT_ENABLED_STATE_ENABLED = 1;
    public static final int COMPONENT_ENABLED_STATE_DISABLED = 2;

    /** 앱의 부품을 켜고 끄는 것: 메아리는 매니페스트대로만 안다. */
    public int getComponentEnabledSetting(android.content.ComponentName componentName) {
        return COMPONENT_ENABLED_STATE_DEFAULT;
    }

    public void setComponentEnabledSetting(android.content.ComponentName componentName,
            int newState, int flags) {
        Host.notice("PackageManager.setComponentEnabledSetting");
    }

    /** 다른 앱과 자료를 나누는 곳(ContentProvider): 메아리에는 없다. */
    public android.content.pm.ProviderInfo resolveContentProvider(String name, int flags) {
        return null;
    }

    /** 이 앱의 정보 (Context.getApplicationInfo도 이것을 준다). */
    public static ApplicationInfo appInfo() {
        ApplicationInfo info = new ApplicationInfo();
        info.packageName = Host.packageName();
        info.processName = info.packageName;
        info.dataDir = Host.dataDir();
        return info;
    }

    public ApplicationInfo getApplicationInfo(String packageName, int flags)
            throws NameNotFoundException {
        if (!Host.packageName().equals(packageName)) {
            throw new NameNotFoundException(packageName);
        }
        return appInfo();
    }

    public PackageInfo getPackageInfo(String packageName, int flags)
            throws NameNotFoundException {
        if (!Host.packageName().equals(packageName)) {
            throw new NameNotFoundException(packageName);
        }
        PackageInfo info = new PackageInfo();
        info.packageName = packageName;
        info.versionName = Host.versionName();
        info.versionCode = Host.versionCode();
        info.applicationInfo = appInfo();
        return info;
    }

    /** 이 앱의 매니페스트에 적힌 화면 하나에 대한 것. */
    public ActivityInfo getActivityInfo(android.content.ComponentName component, int flags)
            throws NameNotFoundException {
        String[] values = Host.packageName().equals(component.getPackageName())
                ? Host.activityMetaData(component.getClassName()) : null;
        if (values == null) {
            throw new NameNotFoundException(component.toString());
        }
        ActivityInfo info = new ActivityInfo();
        info.name = component.getClassName();
        info.packageName = component.getPackageName();
        info.applicationInfo = new ApplicationInfo();
        info.applicationInfo.packageName = info.packageName;
        if ((flags & GET_META_DATA) != 0 && values.length > 0) {
            android.os.Bundle bundle = new android.os.Bundle();
            for (int i = 0; i + 2 < values.length; i += 3) {
                String kind = values[i + 1];
                if ("i".equals(kind)) {
                    bundle.putInt(values[i], Integer.parseInt(values[i + 2]));
                } else if ("b".equals(kind)) {
                    bundle.putBoolean(values[i], "true".equals(values[i + 2]));
                } else {
                    bundle.putString(values[i], values[i + 2]);
                }
            }
            info.metaData = bundle;
        }
        return info;
    }

    /** 앱을 켜는 Intent. 이 앱의 것만 있다 (다른 앱은 없어서 null). */
    public android.content.Intent getLaunchIntentForPackage(String packageName) {
        String launcher = Host.packageName().equals(packageName) ? Host.launcherActivity() : null;
        if (launcher == null) {
            return null;
        }
        try {
            android.content.Intent intent =
                    new android.content.Intent(android.content.Intent.ACTION_MAIN);
            intent.setClass(null, Class.forName(launcher));
            return intent;
        } catch (ClassNotFoundException e) {
            return null;
        }
    }

    /** 다른 앱은 없다: 어떤 기능도 갖추지 않았다고 대답한다. */
    public boolean hasSystemFeature(String name) {
        return false;
    }

    public int checkPermission(String permName, String pkgName) {
        return PERMISSION_GRANTED;
    }
}
