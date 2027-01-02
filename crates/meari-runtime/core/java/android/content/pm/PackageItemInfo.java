/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.pm;

import android.os.Bundle;

/** 매니페스트에 적힌 것 하나(앱, 화면, 서비스 등)의 공통 정보. */
public class PackageItemInfo {
    public String name;
    public String packageName;
    public int labelRes;
    public CharSequence nonLocalizedLabel;
    public int icon;
    public int banner;
    public int logo;
    public Bundle metaData;

    /** 이름 붙은 값이 가리키는 XML 리소스를 연다. 그런 값이 없으면 null. */
    public android.content.res.XmlResourceParser loadXmlMetaData(PackageManager pm, String name) {
        if (metaData != null) {
            int id = metaData.getInt(name);
            if (id != 0) {
                return dev.meari.android.Host.anyContext().getResources().getXml(id);
            }
        }
        return null;
    }

    public PackageItemInfo() {
    }

    public PackageItemInfo(PackageItemInfo orig) {
        name = orig.name;
        packageName = orig.packageName;
        labelRes = orig.labelRes;
        nonLocalizedLabel = orig.nonLocalizedLabel;
        icon = orig.icon;
        metaData = orig.metaData;
    }

    public CharSequence loadLabel(PackageManager pm) {
        if (nonLocalizedLabel != null) {
            return nonLocalizedLabel;
        }
        return name != null ? name : packageName;
    }

    public android.graphics.drawable.Drawable loadIcon(PackageManager pm) {
        return pm.getDefaultActivityIcon();
    }
}
