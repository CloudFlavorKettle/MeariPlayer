/*
 * 메아리 플레이어가 직접 쓴 파일 (Apache-2.0). 공개된 API 설명과, 이 클래스를 쓰는 쪽이
 * 기대하는 모양에 맞춰 새로 썼다. AOSP의 것은 기계어 라이브러리(ICU, 시간대 자료)에 기대어
 * 쓸 수 없다.
 */
package libcore.icu;

import java.util.Locale;

/** 언어별 자료가 있는 곳들의 목록. 메아리가 아는 언어는 영어와 한국어뿐이다. */
public final class ICU {
    private ICU() {
    }

    private static Locale[] known() {
        return new Locale[] {Locale.ROOT, Locale.ENGLISH, Locale.US, Locale.UK, Locale.KOREAN,
                Locale.KOREA};
    }

    // 메아리에는 ICU가 없다. 판 이름을 묻는 곳에는 빈 글로 답한다.
    public static String getIcuVersion() {
        return "";
    }

    public static String getUnicodeVersion() {
        return "";
    }

    public static String getCldrVersion() {
        return "";
    }

    public static Locale[] getAvailableLocales() {
        return known();
    }

    public static Locale[] getAvailableCalendarLocales() {
        return known();
    }

    public static Locale[] getAvailableDateFormatLocales() {
        return known();
    }

    public static Locale[] getAvailableDateFormatSymbolsLocales() {
        return known();
    }

    public static Locale[] getAvailableDecimalFormatSymbolsLocales() {
        return known();
    }

    public static Locale[] getAvailableNumberFormatLocales() {
        return known();
    }
}
