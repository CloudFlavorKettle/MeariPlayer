/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time;

import java.io.Serializable;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeParseException;
import java.time.temporal.Temporal;
import java.time.temporal.TemporalAmount;
import java.time.temporal.TemporalUnit;

/** 날짜 없는 시각 (시, 분, 초, 나노초). */
public final class LocalTime implements Temporal, Comparable<LocalTime>, Serializable {
    public static final LocalTime MIDNIGHT = new LocalTime(0);
    public static final LocalTime MIN = MIDNIGHT;
    public static final LocalTime NOON = new LocalTime(12 * 3600L * Times.NANOS_PER_SECOND);
    public static final LocalTime MAX = new LocalTime(Times.NANOS_PER_DAY - 1);

    /** 자정부터의 나노초. */
    private final long nanoOfDay;

    private LocalTime(long nanoOfDay) {
        this.nanoOfDay = nanoOfDay;
    }

    public static LocalTime of(int hour, int minute) {
        return of(hour, minute, 0, 0);
    }

    public static LocalTime of(int hour, int minute, int second) {
        return of(hour, minute, second, 0);
    }

    public static LocalTime of(int hour, int minute, int second, int nanoOfSecond) {
        Times.check("HourOfDay", hour, 0, 23);
        Times.check("MinuteOfHour", minute, 0, 59);
        Times.check("SecondOfMinute", second, 0, 59);
        Times.check("NanoOfSecond", nanoOfSecond, 0, 999999999);
        return new LocalTime(
                (hour * 3600L + minute * 60L + second) * Times.NANOS_PER_SECOND + nanoOfSecond);
    }

    public static LocalTime ofSecondOfDay(long secondOfDay) {
        Times.check("SecondOfDay", secondOfDay, 0, 86399);
        return new LocalTime(secondOfDay * Times.NANOS_PER_SECOND);
    }

    public static LocalTime ofNanoOfDay(long nanoOfDay) {
        Times.check("NanoOfDay", nanoOfDay, 0, Times.NANOS_PER_DAY - 1);
        return new LocalTime(nanoOfDay);
    }

    public static LocalTime now() {
        return LocalDateTime.now().toLocalTime();
    }

    public static LocalTime now(ZoneId zone) {
        return LocalDateTime.now(zone).toLocalTime();
    }

    public static LocalTime now(Clock clock) {
        return LocalDateTime.now(clock).toLocalTime();
    }

    /** "10:15", "10:15:30", "10:15:30.123" 꼴. */
    public static LocalTime parse(CharSequence text) {
        String s = text.toString();
        try {
            String[] parts = s.split(":");
            if (parts.length < 2 || parts.length > 3 || parts[0].length() != 2
                    || parts[1].length() != 2) {
                throw new DateTimeParseException("Text '" + s + "' could not be parsed", s, 0);
            }
            int second = 0;
            int nano = 0;
            if (parts.length == 3) {
                int dot = parts[2].indexOf('.');
                String whole = dot < 0 ? parts[2] : parts[2].substring(0, dot);
                second = Integer.parseInt(whole);
                if (dot >= 0) {
                    String digits = (parts[2].substring(dot + 1) + "000000000").substring(0, 9);
                    nano = Integer.parseInt(digits);
                }
            }
            return of(Integer.parseInt(parts[0]), Integer.parseInt(parts[1]), second, nano);
        } catch (NumberFormatException e) {
            throw new DateTimeParseException("Text '" + s + "' could not be parsed", s, 0, e);
        }
    }

    public static LocalTime parse(CharSequence text, DateTimeFormatter formatter) {
        return formatter.parseDateTime(text).toLocalTime();
    }

    public int getHour() {
        return (int) (nanoOfDay / (3600L * Times.NANOS_PER_SECOND));
    }

    public int getMinute() {
        return (int) (nanoOfDay / (60L * Times.NANOS_PER_SECOND) % 60);
    }

    public int getSecond() {
        return (int) (nanoOfDay / Times.NANOS_PER_SECOND % 60);
    }

    public int getNano() {
        return (int) (nanoOfDay % Times.NANOS_PER_SECOND);
    }

    public int toSecondOfDay() {
        return (int) (nanoOfDay / Times.NANOS_PER_SECOND);
    }

    public long toNanoOfDay() {
        return nanoOfDay;
    }

    public LocalTime withHour(int hour) {
        return of(hour, getMinute(), getSecond(), getNano());
    }

    public LocalTime withMinute(int minute) {
        return of(getHour(), minute, getSecond(), getNano());
    }

    public LocalTime withSecond(int second) {
        return of(getHour(), getMinute(), second, getNano());
    }

    public LocalTime withNano(int nano) {
        return of(getHour(), getMinute(), getSecond(), nano);
    }

    public LocalTime plusNanos(long nanos) {
        return new LocalTime(Times.floorMod(nanoOfDay + nanos % Times.NANOS_PER_DAY, Times.NANOS_PER_DAY));
    }

    public LocalTime plusSeconds(long seconds) {
        return plusNanos((seconds % 86400) * Times.NANOS_PER_SECOND);
    }

    public LocalTime plusMinutes(long minutes) {
        return plusSeconds((minutes % 1440) * 60);
    }

    public LocalTime plusHours(long hours) {
        return plusSeconds((hours % 24) * 3600);
    }

    public LocalTime minusNanos(long nanos) {
        return plusNanos(-(nanos % Times.NANOS_PER_DAY));
    }

    public LocalTime minusSeconds(long seconds) {
        return plusSeconds(-(seconds % 86400));
    }

    public LocalTime minusMinutes(long minutes) {
        return plusMinutes(-(minutes % 1440));
    }

    public LocalTime minusHours(long hours) {
        return plusHours(-(hours % 24));
    }

    public LocalTime plus(TemporalAmount amount) {
        return (LocalTime) amount.addTo(this);
    }

    public LocalTime minus(TemporalAmount amount) {
        return (LocalTime) amount.subtractFrom(this);
    }

    @Override
    public LocalTime plus(long amount, TemporalUnit unit) {
        long per = Times.nanosOf(unit);
        if (per < 0 || per >= Times.NANOS_PER_DAY) {
            throw new DateTimeException("Unsupported unit: " + unit);
        }
        return plusNanos((amount % (Times.NANOS_PER_DAY / per)) * per);
    }

    @Override
    public LocalTime minus(long amount, TemporalUnit unit) {
        return plus(-amount, unit);
    }

    @Override
    public long until(Temporal end, TemporalUnit unit) {
        long per = Times.nanosOf(unit);
        if (per < 0 || per >= Times.NANOS_PER_DAY) {
            throw new DateTimeException("Unsupported unit: " + unit);
        }
        LocalTime other =
                end instanceof LocalTime
                        ? (LocalTime) end
                        : end instanceof LocalDateTime
                                ? ((LocalDateTime) end).toLocalTime()
                                : ((ZonedDateTime) end).toLocalTime();
        return (other.nanoOfDay - nanoOfDay) / per;
    }

    public LocalDateTime atDate(LocalDate date) {
        return LocalDateTime.of(date, this);
    }

    public String format(DateTimeFormatter formatter) {
        return formatter.format(this);
    }

    public boolean isAfter(LocalTime other) {
        return nanoOfDay > other.nanoOfDay;
    }

    public boolean isBefore(LocalTime other) {
        return nanoOfDay < other.nanoOfDay;
    }

    @Override
    public int compareTo(LocalTime other) {
        return nanoOfDay < other.nanoOfDay ? -1 : nanoOfDay > other.nanoOfDay ? 1 : 0;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof LocalTime && ((LocalTime) other).nanoOfDay == nanoOfDay;
    }

    @Override
    public int hashCode() {
        return (int) (nanoOfDay ^ (nanoOfDay >>> 32));
    }

    @Override
    public String toString() {
        return toString(false);
    }

    /** "10:15", "10:15:30", "10:15:30.123" 꼴. `seconds`면 초가 0이어도 쓴다. */
    String toString(boolean seconds) {
        StringBuilder out = new StringBuilder();
        out.append(Times.pad(getHour(), 2)).append(':').append(Times.pad(getMinute(), 2));
        int second = getSecond();
        int nano = getNano();
        if (seconds || second > 0 || nano > 0) {
            out.append(':').append(Times.pad(second, 2));
            if (nano > 0) {
                String digits = Times.pad(nano, 9);
                int keep = nano % 1000000 == 0 ? 3 : nano % 1000 == 0 ? 6 : 9;
                out.append('.').append(digits, 0, keep);
            }
        }
        return out.toString();
    }
}
