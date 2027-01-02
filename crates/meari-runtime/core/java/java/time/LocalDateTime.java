/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time;

import java.io.Serializable;
import java.time.chrono.ChronoLocalDateTime;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeParseException;
import java.time.temporal.Temporal;
import java.time.temporal.TemporalAmount;
import java.time.temporal.TemporalUnit;

/** 시간대 없는 날짜와 시각. */
public final class LocalDateTime implements ChronoLocalDateTime<LocalDate>, Serializable {
    private final LocalDate date;
    private final LocalTime time;

    private LocalDateTime(LocalDate date, LocalTime time) {
        this.date = date;
        this.time = time;
    }

    public static LocalDateTime of(LocalDate date, LocalTime time) {
        if (date == null || time == null) {
            throw new NullPointerException();
        }
        return new LocalDateTime(date, time);
    }

    public static LocalDateTime of(int year, int month, int day, int hour, int minute) {
        return of(LocalDate.of(year, month, day), LocalTime.of(hour, minute));
    }

    public static LocalDateTime of(
            int year, int month, int day, int hour, int minute, int second) {
        return of(LocalDate.of(year, month, day), LocalTime.of(hour, minute, second));
    }

    public static LocalDateTime of(
            int year, int month, int day, int hour, int minute, int second, int nano) {
        return of(LocalDate.of(year, month, day), LocalTime.of(hour, minute, second, nano));
    }

    public static LocalDateTime of(int year, Month month, int day, int hour, int minute) {
        return of(year, month.getValue(), day, hour, minute);
    }

    public static LocalDateTime of(
            int year, Month month, int day, int hour, int minute, int second) {
        return of(year, month.getValue(), day, hour, minute, second);
    }

    public static LocalDateTime ofEpochSecond(long epochSecond, int nano, ZoneOffset offset) {
        long local = epochSecond + offset.getTotalSeconds();
        return of(
                LocalDate.ofEpochDay(Times.floorDiv(local, 86400)),
                LocalTime.ofNanoOfDay(Times.floorMod(local, 86400) * Times.NANOS_PER_SECOND + nano));
    }

    public static LocalDateTime ofInstant(Instant instant, ZoneId zone) {
        int offset = zone.offsetAt(instant.getEpochSecond());
        return ofEpochSecond(
                instant.getEpochSecond(), instant.getNano(), ZoneOffset.ofTotalSeconds(offset));
    }

    public static LocalDateTime now() {
        return now(Clock.systemDefaultZone());
    }

    public static LocalDateTime now(ZoneId zone) {
        return now(Clock.system(zone));
    }

    public static LocalDateTime now(Clock clock) {
        return ofInstant(clock.instant(), clock.getZone());
    }

    /** "2020-01-31T10:15:30" 꼴. */
    public static LocalDateTime parse(CharSequence text) {
        String s = text.toString();
        int at = s.indexOf('T');
        if (at < 0) {
            throw new DateTimeParseException("Text '" + s + "' could not be parsed", s, 0);
        }
        return of(LocalDate.parse(s.substring(0, at)), LocalTime.parse(s.substring(at + 1)));
    }

    public static LocalDateTime parse(CharSequence text, DateTimeFormatter formatter) {
        return formatter.parseDateTime(text);
    }

    public LocalDate toLocalDate() {
        return date;
    }

    public LocalTime toLocalTime() {
        return time;
    }

    public int getYear() {
        return date.getYear();
    }

    public int getMonthValue() {
        return date.getMonthValue();
    }

    public Month getMonth() {
        return date.getMonth();
    }

    public int getDayOfMonth() {
        return date.getDayOfMonth();
    }

    public int getDayOfYear() {
        return date.getDayOfYear();
    }

    public DayOfWeek getDayOfWeek() {
        return date.getDayOfWeek();
    }

    public int getHour() {
        return time.getHour();
    }

    public int getMinute() {
        return time.getMinute();
    }

    public int getSecond() {
        return time.getSecond();
    }

    public int getNano() {
        return time.getNano();
    }

    public LocalDateTime withYear(int year) {
        return of(date.withYear(year), time);
    }

    public LocalDateTime withMonth(int month) {
        return of(date.withMonth(month), time);
    }

    public LocalDateTime withDayOfMonth(int day) {
        return of(date.withDayOfMonth(day), time);
    }

    public LocalDateTime withHour(int hour) {
        return of(date, time.withHour(hour));
    }

    public LocalDateTime withMinute(int minute) {
        return of(date, time.withMinute(minute));
    }

    public LocalDateTime withSecond(int second) {
        return of(date, time.withSecond(second));
    }

    public LocalDateTime withNano(int nano) {
        return of(date, time.withNano(nano));
    }

    public LocalDateTime plusYears(long years) {
        return of(date.plusYears(years), time);
    }

    public LocalDateTime plusMonths(long months) {
        return of(date.plusMonths(months), time);
    }

    public LocalDateTime plusWeeks(long weeks) {
        return of(date.plusWeeks(weeks), time);
    }

    public LocalDateTime plusDays(long days) {
        return of(date.plusDays(days), time);
    }

    public LocalDateTime plusHours(long hours) {
        return plusSeconds(hours * 3600L);
    }

    public LocalDateTime plusMinutes(long minutes) {
        return plusSeconds(minutes * 60L);
    }

    public LocalDateTime plusSeconds(long seconds) {
        long total = time.toSecondOfDay() + seconds;
        return of(
                date.plusDays(Times.floorDiv(total, 86400)),
                LocalTime.ofNanoOfDay(
                        Times.floorMod(total, 86400) * Times.NANOS_PER_SECOND + time.getNano()));
    }

    public LocalDateTime plusNanos(long nanos) {
        long total = time.getNano() + nanos % Times.NANOS_PER_SECOND;
        LocalDateTime moved =
                plusSeconds(nanos / Times.NANOS_PER_SECOND + Times.floorDiv(total, Times.NANOS_PER_SECOND));
        return moved.withNano((int) Times.floorMod(total, Times.NANOS_PER_SECOND));
    }

    public LocalDateTime minusYears(long years) {
        return plusYears(-years);
    }

    public LocalDateTime minusMonths(long months) {
        return plusMonths(-months);
    }

    public LocalDateTime minusWeeks(long weeks) {
        return plusWeeks(-weeks);
    }

    public LocalDateTime minusDays(long days) {
        return plusDays(-days);
    }

    public LocalDateTime minusHours(long hours) {
        return plusHours(-hours);
    }

    public LocalDateTime minusMinutes(long minutes) {
        return plusMinutes(-minutes);
    }

    public LocalDateTime minusSeconds(long seconds) {
        return plusSeconds(-seconds);
    }

    public LocalDateTime minusNanos(long nanos) {
        return plusNanos(-nanos);
    }

    public LocalDateTime plus(TemporalAmount amount) {
        return (LocalDateTime) amount.addTo(this);
    }

    public LocalDateTime minus(TemporalAmount amount) {
        return (LocalDateTime) amount.subtractFrom(this);
    }

    @Override
    public LocalDateTime plus(long amount, TemporalUnit unit) {
        long per = Times.nanosOf(unit);
        if (per < 0) {
            return of(date.plus(amount, unit), time);
        }
        if (per >= Times.NANOS_PER_SECOND) {
            return plusSeconds(amount * (per / Times.NANOS_PER_SECOND));
        }
        return plusNanos(amount * per);
    }

    @Override
    public LocalDateTime minus(long amount, TemporalUnit unit) {
        return plus(-amount, unit);
    }

    @Override
    public long until(Temporal end, TemporalUnit unit) {
        LocalDateTime other =
                end instanceof LocalDateTime
                        ? (LocalDateTime) end
                        : ((ZonedDateTime) end).toLocalDateTime();
        if (Times.nanosOf(unit) < 0) {
            LocalDate last = other.date;
            if (last.isAfter(date) && other.time.isBefore(time)) {
                last = last.minusDays(1);
            } else if (last.isBefore(date) && other.time.isAfter(time)) {
                last = last.plusDays(1);
            }
            return date.until(last, unit);
        }
        return Times.between(this, other, unit);
    }

    public LocalDateTime truncatedTo(TemporalUnit unit) {
        long per = Times.nanosOf(unit);
        if (per < 0 || per > Times.NANOS_PER_DAY) {
            throw new DateTimeException("Unit is too large to be used for truncation");
        }
        long nanos = time.toNanoOfDay();
        return of(date, LocalTime.ofNanoOfDay(nanos - nanos % per));
    }

    public ZonedDateTime atZone(ZoneId zone) {
        return ZonedDateTime.of(this, zone);
    }

    public long toEpochSecond(ZoneOffset offset) {
        return date.toEpochDay() * 86400L + time.toSecondOfDay() - offset.getTotalSeconds();
    }

    public Instant toInstant(ZoneOffset offset) {
        return Instant.ofEpochSecond(toEpochSecond(offset), time.getNano());
    }

    public String format(DateTimeFormatter formatter) {
        return formatter.format(this);
    }

    private int order(ChronoLocalDateTime<?> other) {
        LocalDateTime that = (LocalDateTime) other;
        int byDate = date.compareTo(that.date);
        return byDate != 0 ? byDate : time.compareTo(that.time);
    }

    @Override
    public boolean isAfter(ChronoLocalDateTime<?> other) {
        return order(other) > 0;
    }

    @Override
    public boolean isBefore(ChronoLocalDateTime<?> other) {
        return order(other) < 0;
    }

    @Override
    public boolean isEqual(ChronoLocalDateTime<?> other) {
        return order(other) == 0;
    }

    @Override
    public int compareTo(ChronoLocalDateTime<?> other) {
        return order(other);
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof LocalDateTime
                && ((LocalDateTime) other).date.equals(date)
                && ((LocalDateTime) other).time.equals(time);
    }

    @Override
    public int hashCode() {
        return date.hashCode() ^ time.hashCode();
    }

    @Override
    public String toString() {
        return toString(false);
    }

    String toString(boolean seconds) {
        return date.toString() + "T" + time.toString(seconds);
    }
}
