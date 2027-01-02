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

    public static final int GET_SERVICES = 4;
    public static final int GET_RECEIVERS = 2;
    public static final int GET_PROVIDERS = 8;
    public static final int GET_SIGNATURES = 64;
    public static final int GET_PERMISSIONS = 4096;
    public static final int GET_CONFIGURATIONS = 16384;
    public static final int GET_SHARED_LIBRARY_FILES = 1024;
    public static final int GET_INTENT_FILTERS = 32;
    public static final int GET_RESOLVED_FILTER = 64;
    public static final int MATCH_DEFAULT_ONLY = 65536;
    public static final int MATCH_ALL = 131072;
    public static final int DONT_KILL_APP = 1;
    public static final int SIGNATURE_MATCH = 0;
    public static final int SIGNATURE_NO_MATCH = -3;
    public static final int SIGNATURE_UNKNOWN_PACKAGE = -4;
    public static final String FEATURE_TOUCHSCREEN = "android.hardware.touchscreen";
    public static final String FEATURE_CAMERA = "android.hardware.camera";
    public static final String FEATURE_CAMERA_ANY = "android.hardware.camera.any";
    public static final String FEATURE_CAMERA_FLASH = "android.hardware.camera.flash";
    public static final String FEATURE_BLUETOOTH = "android.hardware.bluetooth";
    public static final String FEATURE_BLUETOOTH_LE = "android.hardware.bluetooth_le";
    public static final String FEATURE_LOCATION = "android.hardware.location";
    public static final String FEATURE_LOCATION_GPS = "android.hardware.location.gps";
    public static final String FEATURE_MICROPHONE = "android.hardware.microphone";
    public static final String FEATURE_NFC = "android.hardware.nfc";
    public static final String FEATURE_TELEPHONY = "android.hardware.telephony";
    public static final String FEATURE_WIFI = "android.hardware.wifi";
    public static final String FEATURE_SENSOR_ACCELEROMETER = "android.hardware.sensor.accelerometer";
    public static final String FEATURE_SENSOR_COMPASS = "android.hardware.sensor.compass";
    public static final String FEATURE_FINGERPRINT = "android.hardware.fingerprint";
    public static final String FEATURE_LEANBACK = "android.software.leanback";
    public static final String FEATURE_TELEVISION = "android.hardware.type.television";
    public static final String FEATURE_WATCH = "android.hardware.type.watch";
    public static final String FEATURE_APP_WIDGETS = "android.software.app_widgets";
    public static final String FEATURE_WEBVIEW = "android.software.webview";

    // 부탁(Intent)을 들어줄 다른 앱을 찾는 것: 메아리에는 다른 앱이 없어서 언제나 비어 있다
    // (폰에 그런 앱이 하나도 깔려 있지 않을 때와 같다).
    public java.util.List<ResolveInfo> queryIntentActivities(android.content.Intent intent, int flags) {
        return new java.util.ArrayList<ResolveInfo>();
    }

    public java.util.List<ResolveInfo> queryIntentActivityOptions(android.content.ComponentName caller,
            android.content.Intent[] specifics, android.content.Intent intent, int flags) {
        return new java.util.ArrayList<ResolveInfo>();
    }

    public java.util.List<ResolveInfo> queryIntentServices(android.content.Intent intent, int flags) {
        return new java.util.ArrayList<ResolveInfo>();
    }

    public java.util.List<ResolveInfo> queryBroadcastReceivers(android.content.Intent intent, int flags) {
        return new java.util.ArrayList<ResolveInfo>();
    }

    public java.util.List<ResolveInfo> queryIntentContentProviders(android.content.Intent intent, int flags) {
        return new java.util.ArrayList<ResolveInfo>();
    }

    public ResolveInfo resolveActivity(android.content.Intent intent, int flags) {
        return null;
    }

    public ResolveInfo resolveService(android.content.Intent intent, int flags) {
        return null;
    }

    public java.util.List<PackageInfo> getInstalledPackages(int flags) {
        java.util.ArrayList<PackageInfo> out = new java.util.ArrayList<PackageInfo>();
        try {
            out.add(getPackageInfo(Host.packageName(), flags));
        } catch (NameNotFoundException e) {
            // 자기 앱은 언제나 있다.
        }
        return out;
    }

    public java.util.List<ApplicationInfo> getInstalledApplications(int flags) {
        java.util.ArrayList<ApplicationInfo> out = new java.util.ArrayList<ApplicationInfo>();
        out.add(appInfo());
        return out;
    }

    public String[] getPackagesForUid(int uid) {
        return new String[] {Host.packageName()};
    }

    public String getNameForUid(int uid) {
        return Host.packageName();
    }

    /** 서명 견주기: 메아리는 서명을 확인하지 않는다. 자기 앱끼리만 같다고 답한다. */
    public int checkSignatures(String pkg1, String pkg2) {
        String mine = Host.packageName();
        if (mine.equals(pkg1) && mine.equals(pkg2)) {
            return SIGNATURE_MATCH;
        }
        return SIGNATURE_UNKNOWN_PACKAGE;
    }

    public int checkSignatures(int uid1, int uid2) {
        return SIGNATURE_MATCH;
    }

    public ServiceInfo getServiceInfo(android.content.ComponentName component, int flags)
            throws NameNotFoundException {
        if (!Host.packageName().equals(component.getPackageName())) {
            throw new NameNotFoundException(component.toString());
        }
        ServiceInfo info = new ServiceInfo();
        info.name = component.getClassName();
        info.packageName = component.getPackageName();
        info.applicationInfo = appInfo();
        info.metaData = metaData(info.name);
        return info;
    }

    public ActivityInfo getReceiverInfo(android.content.ComponentName component, int flags)
            throws NameNotFoundException {
        if (!Host.packageName().equals(component.getPackageName())) {
            throw new NameNotFoundException(component.toString());
        }
        ActivityInfo info = new ActivityInfo();
        info.name = component.getClassName();
        info.packageName = component.getPackageName();
        info.applicationInfo = appInfo();
        info.metaData = metaData(info.name);
        return info;
    }

    public ProviderInfo getProviderInfo(android.content.ComponentName component, int flags)
            throws NameNotFoundException {
        if (!Host.packageName().equals(component.getPackageName())) {
            throw new NameNotFoundException(component.toString());
        }
        ProviderInfo info = providerInfo(component.getClassName());
        if (info == null) {
            throw new NameNotFoundException(component.toString());
        }
        return info;
    }

    /** 매니페스트에 적힌 그 클래스의 자료 창구 (메아리의 것). 없으면 null. */
    public static ProviderInfo providerInfo(String className) {
        String[] listed = Host.providers();
        for (int i = 0; i + 3 < listed.length; i += 4) {
            if (listed[i].equals(className)) {
                ProviderInfo info = new ProviderInfo();
                info.name = className;
                info.packageName = Host.packageName();
                info.applicationInfo = appInfo();
                info.authority = listed[i + 1];
                info.exported = "true".equals(listed[i + 2]);
                info.grantUriPermissions = "true".equals(listed[i + 3]);
                info.enabled = true;
                info.metaData = metaData(className);
                return info;
            }
        }
        return null;
    }

    /** 맡은 이름으로 자료 창구 찾기. 이 앱의 것만 있다. */
    public ProviderInfo resolveContentProvider(String name, int flags) {
        String[] listed = Host.providers();
        for (int i = 0; name != null && i + 3 < listed.length; i += 4) {
            String[] parts = listed[i + 1].split(";");
            for (int j = 0; j < parts.length; j++) {
                if (parts[j].trim().equals(name)) {
                    return providerInfo(listed[i]);
                }
            }
        }
        return null;
    }

    /** 매니페스트에서 그 부품에 적어 둔 이름 붙은 값들 (앱 전체의 것은 "<application>"). 없으면 null. */
    static android.os.Bundle metaData(String component) {
        String[] values = Host.activityMetaData(component);
        if (values == null || values.length == 0) {
            return null;
        }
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
        return bundle;
    }

    public PermissionInfo getPermissionInfo(String name, int flags) throws NameNotFoundException {
        throw new NameNotFoundException(name);
    }

    public PackageInfo getPackageArchiveInfo(String archiveFilePath, int flags) {
        return null;
    }

    public FeatureInfo[] getSystemAvailableFeatures() {
        return new FeatureInfo[0];
    }

    public CharSequence getApplicationLabel(ApplicationInfo info) {
        return Host.appLabel();
    }

    /** 아이콘을 그릴 것으로 달라는 것: 메아리는 빈 그림을 준다. */
    public android.graphics.drawable.Drawable getDefaultActivityIcon() {
        return new android.graphics.drawable.ColorDrawable(0);
    }

    public android.graphics.drawable.Drawable getApplicationIcon(String packageName)
            throws NameNotFoundException {
        return getDefaultActivityIcon();
    }

    public android.graphics.drawable.Drawable getApplicationIcon(ApplicationInfo info) {
        return getDefaultActivityIcon();
    }

    public android.graphics.drawable.Drawable getActivityIcon(android.content.ComponentName activityName)
            throws NameNotFoundException {
        return getDefaultActivityIcon();
    }

    public android.graphics.drawable.Drawable getActivityIcon(android.content.Intent intent)
            throws NameNotFoundException {
        return getDefaultActivityIcon();
    }

    public android.graphics.drawable.Drawable getDrawable(String packageName, int resid,
            ApplicationInfo appInfo) {
        return null;
    }

    public android.content.res.Resources getResourcesForApplication(ApplicationInfo app)
            throws NameNotFoundException {
        return getResourcesForApplication(app.packageName);
    }

    public android.content.res.Resources getResourcesForApplication(String appPackageName)
            throws NameNotFoundException {
        if (!Host.packageName().equals(appPackageName)) {
            throw new NameNotFoundException(appPackageName);
        }
        return Host.anyContext().getResources();
    }

    public boolean isSafeMode() {
        return false;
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
        ApplicationInfo info = appInfo();
        info.metaData = metaData("<application>");
        return info;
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
