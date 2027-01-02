/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time;

import java.text.DateFormatSymbols;
import java.time.format.TextStyle;
import java.time.temporal.TemporalAccessor;
import java.util.Locale;

/** 달. 1월이 1이다. */
public enum Month implements TemporalAccessor {
    JANUARY, FEBRUARY, MARCH, APRIL, MAY, JUNE, JULY, AUGUST, SEPTEMBER, OCTOBER, NOVEMBER,
    DECEMBER;

    private static final Month[] ALL = values();

    public static Month of(int value) {
        if (value < 1 || value > 12) {
            throw new DateTimeException("Invalid value for MonthOfYear: " + value);
        }
        return ALL[value - 1];
    }

    public int getValue() {
        return ordinal() + 1;
    }

    public Month plus(long months) {
        return ALL[(int) Times.floorMod(ordinal() + months, 12)];
    }

    public Month minus(long months) {
        return plus(-(months % 12));
    }

    public int length(boolean leapYear) {
        return Times.monthLength(leapYear ? 2000 : 2001, getValue());
    }

    public int minLength() {
        return length(false);
    }

    public int maxLength() {
        return length(true);
    }

    public String getDisplayName(TextStyle style, Locale locale) {
        DateFormatSymbols symbols = new DateFormatSymbols(locale);
        boolean full = style == TextStyle.FULL || style == TextStyle.FULL_STANDALONE;
        String name = (full ? symbols.getMonths() : symbols.getShortMonths())[ordinal()];
        boolean narrow = style == TextStyle.NARROW || style == TextStyle.NARROW_STANDALONE;
        return narrow && name.length() > 0 ? name.substring(0, 1) : name;
    }
}
