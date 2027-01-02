/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time.format;

import java.text.DateFormat;
import java.text.ParsePosition;
import java.text.SimpleDateFormat;
import java.time.DateTimeException;
import java.time.Instant;
import java.time.LocalDate;
import java.time.LocalDateTime;
import java.time.LocalTime;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.time.ZonedDateTime;
import java.time.temporal.TemporalAccessor;
import java.util.Date;
import java.util.Locale;
import java.util.TimeZone;

/**
 * 날짜·시각을 글로 쓰고 읽는 모양. 밑에서 일하는 것은 옛 방식의 SimpleDateFormat이다: 모양 글자는
 * 둘이 함께 아는 것(y M d H h m s S a E 등)만 제대로 되고, 시간대를 쓰는 글자는 "GMT+09:00"
 * 꼴이 된다. 나노초는 밀리초까지만 쓴다.
 */
public final class DateTimeFormatter {
    public static final DateTimeFormatter ISO_LOCAL_DATE = new DateTimeFormatter(1);
    public static final DateTimeFormatter ISO_LOCAL_TIME = new DateTimeFormatter(2);
    public static final DateTimeFormatter ISO_LOCAL_DATE_TIME = new DateTimeFormatter(3);
    public static final DateTimeFormatter ISO_DATE = ISO_LOCAL_DATE;
    public static final DateTimeFormatter ISO_TIME = ISO_LOCAL_TIME;
    public static final DateTimeFormatter ISO_DATE_TIME = new DateTimeFormatter(4);
    public static final DateTimeFormatter ISO_OFFSET_DATE_TIME = ISO_DATE_TIME;
    public static final DateTimeFormatter ISO_ZONED_DATE_TIME = ISO_DATE_TIME;
    public static final DateTimeFormatter ISO_INSTANT = new DateTimeFormatter(5);
    public static final DateTimeFormatter BASIC_ISO_DATE =
            new DateTimeFormatter("yyyyMMdd", Locale.US, null);

    /** 0이면 모양 글자로, 아니면 위의 정해진 모양. */
    private final int iso;
    private final String pattern;
    /** 언어에 맞춘 모양일 때의 길이 (DateFormat의 번호). 쓰지 않으면 -1. */
    private final int dateStyle;
    private final int timeStyle;
    private final Locale locale;
    private final ZoneId zone;

    private DateTimeFormatter(int iso) {
        this(iso, null, -1, -1, Locale.US, null);
    }

    private DateTimeFormatter(String pattern, Locale locale, ZoneId zone) {
        this(0, pattern, -1, -1, locale, zone);
    }

    private DateTimeFormatter(
            int iso, String pattern, int dateStyle, int timeStyle, Locale locale, ZoneId zone) {
        this.iso = iso;
        this.pattern = pattern;
        this.dateStyle = dateStyle;
        this.timeStyle = timeStyle;
        this.locale = locale;
        this.zone = zone;
    }

    public static DateTimeFormatter ofPattern(String pattern) {
        return ofPattern(pattern, Locale.getDefault());
    }

    public static DateTimeFormatter ofPattern(String pattern, Locale locale) {
        // 틀린 모양은 폰에서처럼 만들 때 알린다.
        new SimpleDateFormat(translate(pattern), locale);
        return new DateTimeFormatter(pattern, locale, null);
    }

    public static DateTimeFormatter ofLocalizedDate(FormatStyle style) {
        return new DateTimeFormatter(0, null, style.ordinal(), -1, Locale.getDefault(), null);
    }

    public static DateTimeFormatter ofLocalizedTime(FormatStyle style) {
        return new DateTimeFormatter(0, null, -1, style.ordinal(), Locale.getDefault(), null);
    }

    public static DateTimeFormatter ofLocalizedDateTime(FormatStyle style) {
        return ofLocalizedDateTime(style, style);
    }

    public static DateTimeFormatter ofLocalizedDateTime(FormatStyle date, FormatStyle time) {
        return new DateTimeFormatter(
                0, null, date.ordinal(), time.ordinal(), Locale.getDefault(), null);
    }

    public DateTimeFormatter withLocale(Locale other) {
        return new DateTimeFormatter(iso, pattern, dateStyle, timeStyle, other, zone);
    }

    public DateTimeFormatter withZone(ZoneId other) {
        return new DateTimeFormatter(iso, pattern, dateStyle, timeStyle, locale, other);
    }

    public Locale getLocale() {
        return locale;
    }

    public ZoneId getZone() {
        return zone;
    }

    /** 새 방식에만 있는 모양 글자를 옛 방식의 것으로 옮긴다. */
    private static String translate(String pattern) {
        StringBuilder out = new StringBuilder();
        boolean quoted = false;
        for (int i = 0; i < pattern.length(); i++) {
            char c = pattern.charAt(i);
            if (c == '\'') {
                quoted = !quoted;
            } else if (!quoted) {
                if (c == 'u') {
                    c = 'y';
                } else if (c == 'e') {
                    c = 'E';
                } else if (c == 'n' || c == 'A' || c == 'N') {
                    c = 'S';
                } else if (c == 'x' || c == 'O' || c == 'V' || c == 'v') {
                    c = 'Z';
                } else if (c == '[' || c == ']') {
                    continue;
                }
            }
            out.append(c);
        }
        return out.toString();
    }

    private DateFormat old() {
        DateFormat format;
        if (pattern != null) {
            format = new SimpleDateFormat(translate(pattern), locale);
        } else if (dateStyle >= 0 && timeStyle >= 0) {
            format = DateFormat.getDateTimeInstance(dateStyle, timeStyle, locale);
        } else if (dateStyle >= 0) {
            format = DateFormat.getDateInstance(dateStyle, locale);
        } else {
            format = DateFormat.getTimeInstance(timeStyle, locale);
        }
        format.setLenient(false);
        return format;
    }

    /** 그 값의 벽시계 날짜·시각과, 알면 UTC와의 차이. */
    private LocalDateTime wallClock(TemporalAccessor value, ZoneOffset[] offset) {
        if (value instanceof Instant) {
            if (zone == null) {
                throw new DateTimeException("Unable to format an Instant without a zone");
            }
            value = ZonedDateTime.ofInstant((Instant) value, zone);
        }
        if (value instanceof ZonedDateTime) {
            ZonedDateTime zoned = (ZonedDateTime) value;
            if (zone != null) {
                zoned = zoned.withZoneSameInstant(zone);
            }
            offset[0] = zoned.getOffset();
            return zoned.toLocalDateTime();
        }
        if (value instanceof LocalDateTime) {
            return (LocalDateTime) value;
        }
        if (value instanceof LocalDate) {
            return ((LocalDate) value).atStartOfDay();
        }
        if (value instanceof LocalTime) {
            return LocalDate.EPOCH.atTime((LocalTime) value);
        }
        throw new DateTimeException("Unsupported temporal: " + value);
    }

    public String format(TemporalAccessor value) {
        ZoneOffset[] offset = new ZoneOffset[1];
        if (iso == 5) {
            return value.toString();
        }
        LocalDateTime local = wallClock(value, offset);
        switch (iso) {
            case 1:
                return local.toLocalDate().toString();
            case 2:
                return local.toLocalTime().toString();
            case 3:
                return local.toString();
            case 4:
                return value instanceof ZonedDateTime && zone == null
                        ? value.toString()
                        : local.toString() + (offset[0] == null ? "" : offset[0].getId());
            default:
                break;
        }
        // 벽시계의 값을 UTC의 시각인 셈 치고 옛 방식으로 쓴다. 시간대 글자가 제 값을 쓰도록
        // 차이를 아는 값에는 그 차이의 시간대를 준다.
        DateFormat format = old();
        int seconds = offset[0] == null ? 0 : offset[0].getTotalSeconds();
        String id = "GMT";
        if (seconds != 0) {
            int abs = Math.abs(seconds);
            id = "GMT" + (seconds < 0 ? "-" : "+") + two(abs / 3600) + ":" + two((abs / 60) % 60);
        }
        format.setTimeZone(TimeZone.getTimeZone(id));
        long millis =
                (local.toEpochSecond(ZoneOffset.UTC) - seconds) * 1000L + local.getNano() / 1000000;
        return format.format(new Date(millis));
    }

    private static String two(int value) {
        return value < 10 ? "0" + value : Integer.toString(value);
    }

    public void formatTo(TemporalAccessor value, Appendable out) {
        try {
            out.append(format(value));
        } catch (java.io.IOException e) {
            throw new DateTimeException(e.getMessage(), e);
        }
    }

    /** 글을 날짜와 시각으로 읽는다. 글에 없는 것은 1970년 1월 1일 0시의 것이 된다. */
    public LocalDateTime parseDateTime(CharSequence text) {
        String s = text.toString();
        try {
            switch (iso) {
                case 1:
                    return LocalDate.parse(s).atStartOfDay();
                case 2:
                    return LocalDate.EPOCH.atTime(LocalTime.parse(s));
                case 3:
                    return LocalDateTime.parse(s);
                case 4:
                case 5:
                    int end = s.length();
                    for (int i = s.indexOf('T') + 1; i > 0 && i < s.length(); i++) {
                        char c = s.charAt(i);
                        if (c == 'Z' || c == '+' || c == '-' || c == '[') {
                            end = i;
                            break;
                        }
                    }
                    return LocalDateTime.parse(s.substring(0, end));
                default:
                    break;
            }
        } catch (DateTimeParseException e) {
            throw e;
        } catch (RuntimeException e) {
            throw new DateTimeParseException("Text '" + s + "' could not be parsed", s, 0, e);
        }
        DateFormat format = old();
        format.setTimeZone(TimeZone.getTimeZone("GMT"));
        ParsePosition at = new ParsePosition(0);
        Date date = format.parse(s, at);
        if (date == null || at.getIndex() != s.length()) {
            int where = date == null ? Math.max(at.getErrorIndex(), 0) : at.getIndex();
            throw new DateTimeParseException(
                    "Text '" + s + "' could not be parsed at index " + where, s, where);
        }
        long millis = date.getTime();
        long second = millis >= 0 ? millis / 1000 : -((-millis + 999) / 1000);
        return LocalDateTime.ofEpochSecond(
                second, (int) (millis - second * 1000) * 1000000, ZoneOffset.UTC);
    }

    public TemporalAccessor parse(CharSequence text) {
        return parseDateTime(text);
    }

    @Override
    public String toString() {
        return pattern != null ? pattern : iso != 0 ? "ISO" : "Localized";
    }
}
