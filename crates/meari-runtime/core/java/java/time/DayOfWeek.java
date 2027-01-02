/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time;

import java.text.DateFormatSymbols;
import java.time.format.TextStyle;
import java.time.temporal.TemporalAccessor;
import java.util.Locale;

/** 요일. 월요일이 1이다. */
public enum DayOfWeek implements TemporalAccessor {
    MONDAY, TUESDAY, WEDNESDAY, THURSDAY, FRIDAY, SATURDAY, SUNDAY;

    private static final DayOfWeek[] ALL = values();

    public static DayOfWeek of(int value) {
        if (value < 1 || value > 7) {
            throw new DateTimeException("Invalid value for DayOfWeek: " + value);
        }
        return ALL[value - 1];
    }

    public int getValue() {
        return ordinal() + 1;
    }

    public DayOfWeek plus(long days) {
        return ALL[(int) Times.floorMod(ordinal() + days, 7)];
    }

    public DayOfWeek minus(long days) {
        return plus(-(days % 7));
    }

    public String getDisplayName(TextStyle style, Locale locale) {
        DateFormatSymbols symbols = new DateFormatSymbols(locale);
        // 자바의 옛 달력은 일요일이 1이다.
        int old = ordinal() == 6 ? 1 : ordinal() + 2;
        boolean full = style == TextStyle.FULL || style == TextStyle.FULL_STANDALONE;
        String name = (full ? symbols.getWeekdays() : symbols.getShortWeekdays())[old];
        boolean narrow = style == TextStyle.NARROW || style == TextStyle.NARROW_STANDALONE;
        return narrow && name.length() > 0 ? name.substring(0, 1) : name;
    }
}
