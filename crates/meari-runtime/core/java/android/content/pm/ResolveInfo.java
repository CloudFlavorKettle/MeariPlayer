/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.pm;

import android.content.IntentFilter;

/** 어떤 부탁(Intent)을 들어줄 수 있는 부품 하나. 메아리에는 다른 앱이 없어 거의 만들어지지 않는다. */
public class ResolveInfo {
    public ActivityInfo activityInfo;
    public ServiceInfo serviceInfo;
    public ProviderInfo providerInfo;
    public IntentFilter filter;
    public int priority;
    public int preferredOrder;
    public int match;
    public int specificIndex = -1;
    public boolean isDefault;
    public int labelRes;
    public CharSequence nonLocalizedLabel;
    public int icon;
    public String resolvePackageName;

    public ResolveInfo() {
    }

    public CharSequence loadLabel(PackageManager pm) {
        if (nonLocalizedLabel != null) {
            return nonLocalizedLabel;
        }
        return activityInfo != null ? activityInfo.name : "";
    }

    public android.graphics.drawable.Drawable loadIcon(PackageManager pm) {
        return pm.getDefaultActivityIcon();
    }

    public final int getIconResource() {
        return icon;
    }
}
