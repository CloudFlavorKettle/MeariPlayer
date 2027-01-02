/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time;

import java.time.temporal.ChronoUnit;
import java.time.temporal.Temporal;
import java.time.temporal.TemporalAccessor;
import java.time.temporal.TemporalUnit;

/** java.time의 클래스들이 함께 쓰는 셈. */
final class Times {
    static final long NANOS_PER_SECOND = 1000000000L;
    static final long NANOS_PER_DAY = 86400L * NANOS_PER_SECOND;

    private Times() {
    }

    static long floorDiv(long a, long b) {
        long q = a / b;
        return (a % b != 0 && ((a ^ b) < 0)) ? q - 1 : q;
    }

    static long floorMod(long a, long b) {
        return a - floorDiv(a, b) * b;
    }

    static boolean isLeap(long year) {
        return (year & 3) == 0 && (year % 100 != 0 || year % 400 == 0);
    }

    static int monthLength(long year, int month) {
        switch (month) {
            case 2:
                return isLeap(year) ? 29 : 28;
            case 4:
            case 6:
            case 9:
            case 11:
                return 30;
            default:
                return 31;
        }
    }

    /** 1970-01-01부터 센 날수. 3월을 해의 처음으로 놓고 400년 묶음으로 센다. */
    static long epochDay(long year, int month, int day) {
        long y = month <= 2 ? year - 1 : year;
        long era = floorDiv(y, 400);
        long yearOfEra = y - era * 400;
        long dayOfYear = (153L * (month + (month > 2 ? -3 : 9)) + 2) / 5 + day - 1;
        long dayOfEra = yearOfEra * 365 + yearOfEra / 4 - yearOfEra / 100 + dayOfYear;
        return era * 146097 + dayOfEra - 719468;
    }

    /** 날수를 {해, 달, 날}로. */
    static long[] civil(long epochDay) {
        long z = epochDay + 719468;
        long era = floorDiv(z, 146097);
        long dayOfEra = z - era * 146097;
        long yearOfEra =
                (dayOfEra - dayOfEra / 1460 + dayOfEra / 36524 - dayOfEra / 146096) / 365;
        long dayOfYear = dayOfEra - (365 * yearOfEra + yearOfEra / 4 - yearOfEra / 100);
        long shifted = (5 * dayOfYear + 2) / 153;
        long day = dayOfYear - (153 * shifted + 2) / 5 + 1;
        long month = shifted < 10 ? shifted + 3 : shifted - 9;
        long year = yearOfEra + era * 400 + (month <= 2 ? 1 : 0);
        return new long[] {year, month, day};
    }

    static void check(String name, long value, long min, long max) {
        if (value < min || value > max) {
            throw new DateTimeException(
                    "Invalid value for " + name + " (valid values " + min + " - " + max + "): "
                            + value);
        }
    }

    static String pad(long value, int width) {
        String text = Long.toString(Math.abs(value));
        StringBuilder out = new StringBuilder();
        if (value < 0) {
            out.append('-');
        }
        for (int i = text.length(); i < width; i++) {
            out.append('0');
        }
        return out.append(text).toString();
    }

    /** 시간 단위 하나의 나노초. 날짜 단위면 -1. */
    static long nanosOf(TemporalUnit unit) {
        if (unit instanceof ChronoUnit) {
            switch ((ChronoUnit) unit) {
                case NANOS:
                    return 1L;
                case MICROS:
                    return 1000L;
                case MILLIS:
                    return 1000000L;
                case SECONDS:
                    return NANOS_PER_SECOND;
                case MINUTES:
                    return 60L * NANOS_PER_SECOND;
                case HOURS:
                    return 3600L * NANOS_PER_SECOND;
                case HALF_DAYS:
                    return 43200L * NANOS_PER_SECOND;
                case DAYS:
                    return NANOS_PER_DAY;
                case WEEKS:
                    return 7L * NANOS_PER_DAY;
                default:
                    return -1L;
            }
        }
        throw new DateTimeException("Unsupported unit: " + unit);
    }

    /** 달 단위의 달 수. 달 단위가 아니면 0. */
    static long monthsOf(TemporalUnit unit) {
        if (unit instanceof ChronoUnit) {
            switch ((ChronoUnit) unit) {
                case MONTHS:
                    return 1;
                case YEARS:
                    return 12;
                case DECADES:
                    return 120;
                case CENTURIES:
                    return 1200;
                case MILLENNIA:
                    return 12000;
                default:
                    return 0;
            }
        }
        return 0;
    }

    /** 시각으로 볼 수 있는 값의 {초, 나노초}. 시간대가 없는 값은 UTC로 본다. */
    static long[] instantOf(TemporalAccessor value) {
        if (value instanceof Instant) {
            Instant instant = (Instant) value;
            return new long[] {instant.getEpochSecond(), instant.getNano()};
        }
        if (value instanceof ZonedDateTime) {
            ZonedDateTime zoned = (ZonedDateTime) value;
            return new long[] {zoned.toEpochSecond(), zoned.getNano()};
        }
        if (value instanceof LocalDateTime) {
            LocalDateTime local = (LocalDateTime) value;
            return new long[] {local.toEpochSecond(ZoneOffset.UTC), local.getNano()};
        }
        if (value instanceof LocalTime) {
            LocalTime time = (LocalTime) value;
            return new long[] {time.toSecondOfDay(), time.getNano()};
        }
        if (value instanceof LocalDate) {
            return new long[] {((LocalDate) value).toEpochDay() * 86400L, 0};
        }
        throw new DateTimeException("Unsupported temporal: " + value);
    }

    /** 두 값 사이를 단위로 센 것 (시간 단위만). */
    static long between(Temporal start, Temporal end, TemporalUnit unit) {
        long per = nanosOf(unit);
        if (per < 0) {
            throw new DateTimeException("Unsupported unit: " + unit);
        }
        long[] a = instantOf(start);
        long[] b = instantOf(end);
        long seconds = b[0] - a[0];
        long nanos = b[1] - a[1];
        if (per >= NANOS_PER_SECOND) {
            long whole = seconds + (nanos < 0 && seconds > 0 ? -1 : nanos > 0 && seconds < 0 ? 1 : 0);
            return whole / (per / NANOS_PER_SECOND);
        }
        return (seconds * NANOS_PER_SECOND + nanos) / per;
    }
}
