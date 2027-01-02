/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.format;

import android.content.Context;
import java.text.SimpleDateFormat;
import java.util.Calendar;
import java.util.Date;
import java.util.Locale;

/**
 * 날짜와 시각을 사용자 설정에 맞춰 글로 쓰기. 메아리는 윈도우의 설정을 따르지 않는다:
 * 시각은 언제나 24시간제이고, 날짜의 모양은 자바의 기본 모양(영어)이다.
 */
public class DateFormat {
    public static boolean is24HourFormat(Context context) {
        return true;
    }

    public static java.text.DateFormat getTimeFormat(Context context) {
        return new SimpleDateFormat("HH:mm");
    }

    public static java.text.DateFormat getDateFormat(Context context) {
        return java.text.DateFormat.getDateInstance(java.text.DateFormat.SHORT);
    }

    public static java.text.DateFormat getMediumDateFormat(Context context) {
        return java.text.DateFormat.getDateInstance(java.text.DateFormat.MEDIUM);
    }

    public static java.text.DateFormat getLongDateFormat(Context context) {
        return java.text.DateFormat.getDateInstance(java.text.DateFormat.LONG);
    }

    public static String getBestDateTimePattern(Locale locale, String skeleton) {
        return skeleton;
    }

    public static char[] getDateFormatOrder(Context context) {
        return new char[] {'M', 'd', 'y'};
    }

    public static CharSequence format(CharSequence inFormat, long inTimeInMillis) {
        return format(inFormat, new Date(inTimeInMillis));
    }

    public static CharSequence format(CharSequence inFormat, Calendar inDate) {
        SimpleDateFormat format = new SimpleDateFormat(pattern(inFormat));
        format.setTimeZone(inDate.getTimeZone());
        return format.format(inDate.getTime());
    }

    public static CharSequence format(CharSequence inFormat, Date inDate) {
        return new SimpleDateFormat(pattern(inFormat)).format(inDate);
    }

    /** 안드로이드의 모양 글자 가운데 자바와 다른 것을 옮긴다 (오전·오후 "A"·"aa" → "a"). */
    private static String pattern(CharSequence inFormat) {
        String text = inFormat.toString();
        StringBuilder out = new StringBuilder();
        boolean quoted = false;
        for (int i = 0; i < text.length(); i++) {
            char c = text.charAt(i);
            if (c == '\'') {
                quoted = !quoted;
                out.append(c);
            } else if (!quoted && c == 'A') {
                out.append('a');
            } else {
                out.append(c);
            }
        }
        return out.toString();
    }
}
