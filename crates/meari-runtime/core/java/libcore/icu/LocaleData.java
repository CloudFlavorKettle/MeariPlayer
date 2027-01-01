/*
 * 메아리 플레이어가 직접 쓴 파일 (Apache-2.0). 공개된 API 설명과, 이 클래스를 쓰는 쪽이
 * 기대하는 모양에 맞춰 새로 썼다. AOSP의 것은 기계어 라이브러리(ICU, 시간대 자료)에 기대어
 * 쓸 수 없다.
 */
package libcore.icu;

import java.text.DateFormat;
import java.util.Locale;

/**
 * 언어에 따라 달라지는 이름과 서식 (달·요일 이름, 날짜·숫자 모양). 메아리가 가진 것은 영어(미국식)와
 * 한국어뿐이고, 다른 언어를 물으면 영어로 대답한다.
 */
public final class LocaleData {
    private static LocaleData english;
    private static LocaleData korean;

    public Integer firstDayOfWeek;
    public Integer minimalDaysInFirstWeek;

    public String[] amPm;
    public String[] eras;

    public String[] longMonthNames;
    public String[] shortMonthNames;
    public String[] tinyMonthNames;
    public String[] longStandAloneMonthNames;
    public String[] shortStandAloneMonthNames;
    public String[] tinyStandAloneMonthNames;

    // 요일 이름은 자리 1(일요일)부터 7(토요일)까지 쓴다. 자리 0은 빈 글이다.
    public String[] longWeekdayNames;
    public String[] shortWeekdayNames;
    public String[] tinyWeekdayNames;
    public String[] longStandAloneWeekdayNames;
    public String[] shortStandAloneWeekdayNames;
    public String[] tinyStandAloneWeekdayNames;

    public String yesterday;
    public String today;
    public String tomorrow;

    public String fullTimeFormat;
    public String longTimeFormat;
    public String mediumTimeFormat;
    public String shortTimeFormat;

    public String fullDateFormat;
    public String longDateFormat;
    public String mediumDateFormat;
    public String shortDateFormat;

    public String narrowAm;
    public String narrowPm;

    public String shortDateFormat4;

    public String timeFormat_hm;
    public String timeFormat_Hm;
    public String timeFormat_hms;
    public String timeFormat_Hms;

    public char zeroDigit;
    public char decimalSeparator;
    public char groupingSeparator;
    public char patternSeparator;
    public String percent;
    public char perMill;
    public char monetarySeparator;
    public String minusSign;
    public String exponentSeparator;
    public String infinity;
    public String NaN;

    public String currencySymbol;
    public String internationalCurrencySymbol;

    public String numberPattern;
    public String integerPattern;
    public String currencyPattern;
    public String percentPattern;

    private LocaleData() {
    }

    public static Locale mapInvalidAndNullLocales(Locale locale) {
        if (locale == null) {
            return Locale.getDefault();
        }
        if ("und".equals(locale.toLanguageTag())) {
            return Locale.ROOT;
        }
        return locale;
    }

    public static synchronized LocaleData get(Locale locale) {
        if (locale == null) {
            throw new NullPointerException("locale == null");
        }
        if ("ko".equals(locale.getLanguage())) {
            if (korean == null) {
                korean = make(true);
            }
            return korean;
        }
        if (english == null) {
            english = make(false);
        }
        return english;
    }

    public String getDateFormat(int style) {
        switch (style) {
            case DateFormat.SHORT:
                return shortDateFormat;
            case DateFormat.MEDIUM:
                return mediumDateFormat;
            case DateFormat.LONG:
                return longDateFormat;
            case DateFormat.FULL:
                return fullDateFormat;
            default:
                throw new AssertionError();
        }
    }

    public String getTimeFormat(int style) {
        switch (style) {
            case DateFormat.SHORT:
                return shortTimeFormat;
            case DateFormat.MEDIUM:
                return mediumTimeFormat;
            case DateFormat.LONG:
                return longTimeFormat;
            case DateFormat.FULL:
                return fullTimeFormat;
            default:
                throw new AssertionError();
        }
    }

    /** 자리 0을 비우고 1부터 채운 요일 이름들. */
    private static String[] week(String... names) {
        String[] out = new String[8];
        out[0] = "";
        System.arraycopy(names, 0, out, 1, 7);
        return out;
    }

    private static LocaleData make(boolean ko) {
        LocaleData d = new LocaleData();
        d.firstDayOfWeek = Integer.valueOf(1);
        d.minimalDaysInFirstWeek = Integer.valueOf(1);
        d.zeroDigit = '0';
        d.decimalSeparator = '.';
        d.groupingSeparator = ',';
        d.patternSeparator = ';';
        d.percent = "%";
        d.perMill = '\u2030';
        d.monetarySeparator = '.';
        d.minusSign = "-";
        d.exponentSeparator = "E";
        d.infinity = "\u221E";
        d.NaN = "NaN";
        d.numberPattern = "#,##0.###";
        d.integerPattern = "#,##0";
        d.percentPattern = "#,##0%";
        d.timeFormat_Hm = "HH:mm";
        d.timeFormat_Hms = "HH:mm:ss";
        if (ko) {
            d.amPm = new String[] {"오전", "오후"};
            d.eras = new String[] {"BC", "AD"};
            String[] months = new String[12];
            for (int i = 0; i < 12; i++) {
                months[i] = (i + 1) + "월";
            }
            d.longMonthNames = months;
            d.shortMonthNames = months;
            d.tinyMonthNames = months;
            d.longStandAloneMonthNames = months;
            d.shortStandAloneMonthNames = months;
            d.tinyStandAloneMonthNames = months;
            d.longWeekdayNames = week("일요일", "월요일", "화요일", "수요일", "목요일", "금요일", "토요일");
            d.shortWeekdayNames = week("일", "월", "화", "수", "목", "금", "토");
            d.tinyWeekdayNames = d.shortWeekdayNames;
            d.longStandAloneWeekdayNames = d.longWeekdayNames;
            d.shortStandAloneWeekdayNames = d.shortWeekdayNames;
            d.tinyStandAloneWeekdayNames = d.shortWeekdayNames;
            d.yesterday = "어제";
            d.today = "오늘";
            d.tomorrow = "내일";
            d.fullTimeFormat = "a h시 m분 s초 zzzz";
            d.longTimeFormat = "a h시 m분 s초 z";
            d.mediumTimeFormat = "a h:mm:ss";
            d.shortTimeFormat = "a h:mm";
            d.fullDateFormat = "y년 M월 d일 EEEE";
            d.longDateFormat = "y년 M월 d일";
            d.mediumDateFormat = "y. M. d.";
            d.shortDateFormat = "yy. M. d.";
            d.shortDateFormat4 = "y. M. d.";
            d.narrowAm = "오전";
            d.narrowPm = "오후";
            d.timeFormat_hm = "a h:mm";
            d.timeFormat_hms = "a h:mm:ss";
            d.currencySymbol = "\u20A9";
            d.internationalCurrencySymbol = "KRW";
            d.currencyPattern = "\u00A4#,##0";
        } else {
            d.amPm = new String[] {"AM", "PM"};
            d.eras = new String[] {"BC", "AD"};
            d.longMonthNames = new String[] {"January", "February", "March", "April", "May",
                    "June", "July", "August", "September", "October", "November", "December"};
            d.shortMonthNames = new String[] {"Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul",
                    "Aug", "Sep", "Oct", "Nov", "Dec"};
            d.tinyMonthNames = new String[] {"J", "F", "M", "A", "M", "J", "J", "A", "S", "O",
                    "N", "D"};
            d.longStandAloneMonthNames = d.longMonthNames;
            d.shortStandAloneMonthNames = d.shortMonthNames;
            d.tinyStandAloneMonthNames = d.tinyMonthNames;
            d.longWeekdayNames = week("Sunday", "Monday", "Tuesday", "Wednesday", "Thursday",
                    "Friday", "Saturday");
            d.shortWeekdayNames = week("Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat");
            d.tinyWeekdayNames = week("S", "M", "T", "W", "T", "F", "S");
            d.longStandAloneWeekdayNames = d.longWeekdayNames;
            d.shortStandAloneWeekdayNames = d.shortWeekdayNames;
            d.tinyStandAloneWeekdayNames = d.tinyWeekdayNames;
            d.yesterday = "Yesterday";
            d.today = "Today";
            d.tomorrow = "Tomorrow";
            d.fullTimeFormat = "h:mm:ss a zzzz";
            d.longTimeFormat = "h:mm:ss a z";
            d.mediumTimeFormat = "h:mm:ss a";
            d.shortTimeFormat = "h:mm a";
            d.fullDateFormat = "EEEE, MMMM d, y";
            d.longDateFormat = "MMMM d, y";
            d.mediumDateFormat = "MMM d, y";
            d.shortDateFormat = "M/d/yy";
            d.shortDateFormat4 = "M/d/y";
            d.narrowAm = "a";
            d.narrowPm = "p";
            d.timeFormat_hm = "h:mm a";
            d.timeFormat_hms = "h:mm:ss a";
            d.currencySymbol = "$";
            d.internationalCurrencySymbol = "USD";
            d.currencyPattern = "\u00A4#,##0.00";
        }
        return d;
    }
}
