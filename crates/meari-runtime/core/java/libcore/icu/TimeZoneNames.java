/*
 * 메아리 플레이어가 직접 쓴 파일 (Apache-2.0). 공개된 API 설명과, 이 클래스를 쓰는 쪽이
 * 기대하는 모양에 맞춰 새로 썼다. AOSP의 것은 기계어 라이브러리(ICU, 시간대 자료)에 기대어
 * 쓸 수 없다.
 */
package libcore.icu;

import java.util.Locale;

/** 시간대의 이름 자료. 메아리에는 없어서 언제나 비어 있다 (이름은 "GMT+09:00" 꼴로 나온다). */
public final class TimeZoneNames {
    public static final int OLSON_NAME = 0;
    public static final int LONG_NAME = 1;
    public static final int SHORT_NAME = 2;
    public static final int LONG_NAME_DST = 3;
    public static final int SHORT_NAME_DST = 4;
    public static final int NAME_COUNT = 5;

    private TimeZoneNames() {
    }

    public static String getDisplayName(String[][] zoneStrings, String id, boolean daylight,
            int style) {
        return null;
    }

    public static String[][] getZoneStrings(Locale locale) {
        return new String[0][];
    }

    public static String[] forLocale(Locale locale) {
        return new String[0];
    }
}
