/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.pm;

import android.os.Bundle;

/** 매니페스트에 적힌 화면(Activity) 하나에 대한 것. 메아리가 아는 것은 이름과 적어 둔 값들뿐이다. */
public class ActivityInfo {
    public static final int SCREEN_ORIENTATION_UNSPECIFIED = -1;
    public static final int SCREEN_ORIENTATION_LANDSCAPE = 0;
    public static final int SCREEN_ORIENTATION_PORTRAIT = 1;

    public String name;
    public String packageName;
    /** `<meta-data>`로 적어 둔 값들. 물을 때 GET_META_DATA를 주지 않았으면 null. */
    public Bundle metaData;
    public ApplicationInfo applicationInfo;
    public int screenOrientation = SCREEN_ORIENTATION_UNSPECIFIED;
}
