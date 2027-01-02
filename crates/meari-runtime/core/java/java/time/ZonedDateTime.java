/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time;

import java.io.Serializable;
import java.time.chrono.ChronoZonedDateTime;
import java.time.format.DateTimeFormatter;
import java.time.temporal.Temporal;
import java.time.temporal.TemporalAmount;
import java.time.temporal.TemporalUnit;

/** 시간대가 붙은 날짜와 시각. */
public final class ZonedDateTime implements ChronoZonedDateTime<LocalDate>, Serializable {
    private final LocalDateTime local;
    private final ZoneOffset offset;
    private final ZoneId zone;

    private ZonedDateTime(LocalDateTime local, ZoneOffset offset, ZoneId zone) {
        this.local = local;
        this.offset = offset;
        this.zone = zone;
    }

    public static ZonedDateTime of(LocalDateTime local, ZoneId zone) {
        int seconds = zone.offsetAtLocal(local.toEpochSecond(ZoneOffset.UTC));
        return new ZonedDateTime(local, ZoneOffset.ofTotalSeconds(seconds), zone);
    }

    public static ZonedDateTime of(LocalDate date, LocalTime time, ZoneId zone) {
        return of(LocalDateTime.of(date, time), zone);
    }

    public static ZonedDateTime of(
            int year, int month, int day, int hour, int minute, int second, int nano,
            ZoneId zone) {
        return of(LocalDateTime.of(year, month, day, hour, minute, second, nano), zone);
    }

    public static ZonedDateTime ofInstant(Instant instant, ZoneId zone) {
        ZoneOffset at = ZoneOffset.ofTotalSeconds(zone.offsetAt(instant.getEpochSecond()));
        return new ZonedDateTime(
                LocalDateTime.ofEpochSecond(instant.getEpochSecond(), instant.getNano(), at),
                at,
                zone);
    }

    public static ZonedDateTime now() {
        return now(Clock.systemDefaultZone());
    }

    public static ZonedDateTime now(ZoneId zone) {
        return now(Clock.system(zone));
    }

    public static ZonedDateTime now(Clock clock) {
        return ofInstant(clock.instant(), clock.getZone());
    }

    public ZoneId getZone() {
        return zone;
    }

    public ZoneOffset getOffset() {
        return offset;
    }

    public LocalDateTime toLocalDateTime() {
        return local;
    }

    public LocalDate toLocalDate() {
        return local.toLocalDate();
    }

    public LocalTime toLocalTime() {
        return local.toLocalTime();
    }

    public int getYear() {
        return local.getYear();
    }

    public int getMonthValue() {
        return local.getMonthValue();
    }

    public Month getMonth() {
        return local.getMonth();
    }

    public int getDayOfMonth() {
        return local.getDayOfMonth();
    }

    public int getDayOfYear() {
        return local.getDayOfYear();
    }

    public DayOfWeek getDayOfWeek() {
        return local.getDayOfWeek();
    }

    public int getHour() {
        return local.getHour();
    }

    public int getMinute() {
        return local.getMinute();
    }

    public int getSecond() {
        return local.getSecond();
    }

    public int getNano() {
        return local.getNano();
    }

    @Override
    public long toEpochSecond() {
        return local.toEpochSecond(offset);
    }

    @Override
    public Instant toInstant() {
        return Instant.ofEpochSecond(toEpochSecond(), local.getNano());
    }

    public ZonedDateTime withZoneSameInstant(ZoneId other) {
        return ofInstant(toInstant(), other);
    }

    public ZonedDateTime withZoneSameLocal(ZoneId other) {
        return of(local, other);
    }

    private ZonedDateTime moved(LocalDateTime to) {
        return of(to, zone);
    }

    public ZonedDateTime withYear(int year) {
        return moved(local.withYear(year));
    }

    public ZonedDateTime withMonth(int month) {
        return moved(local.withMonth(month));
    }

    public ZonedDateTime withDayOfMonth(int day) {
        return moved(local.withDayOfMonth(day));
    }

    public ZonedDateTime withHour(int hour) {
        return moved(local.withHour(hour));
    }

    public ZonedDateTime withMinute(int minute) {
        return moved(local.withMinute(minute));
    }

    public ZonedDateTime withSecond(int second) {
        return moved(local.withSecond(second));
    }

    public ZonedDateTime withNano(int nano) {
        return moved(local.withNano(nano));
    }

    public ZonedDateTime plusYears(long years) {
        return moved(local.plusYears(years));
    }

    public ZonedDateTime plusMonths(long months) {
        return moved(local.plusMonths(months));
    }

    public ZonedDateTime plusWeeks(long weeks) {
        return moved(local.plusWeeks(weeks));
    }

    public ZonedDateTime plusDays(long days) {
        return moved(local.plusDays(days));
    }

    // 시간 단위는 시간 줄 위에서 더한다 (여름 시간이 바뀌는 날에도 맞게).
    public ZonedDateTime plusHours(long hours) {
        return ofInstant(toInstant().plusSeconds(hours * 3600L), zone);
    }

    public ZonedDateTime plusMinutes(long minutes) {
        return ofInstant(toInstant().plusSeconds(minutes * 60L), zone);
    }

    public ZonedDateTime plusSeconds(long seconds) {
        return ofInstant(toInstant().plusSeconds(seconds), zone);
    }

    public ZonedDateTime plusNanos(long nanos) {
        return ofInstant(toInstant().plusNanos(nanos), zone);
    }

    public ZonedDateTime minusYears(long years) {
        return plusYears(-years);
    }

    public ZonedDateTime minusMonths(long months) {
        return plusMonths(-months);
    }

    public ZonedDateTime minusWeeks(long weeks) {
        return plusWeeks(-weeks);
    }

    public ZonedDateTime minusDays(long days) {
        return plusDays(-days);
    }

    public ZonedDateTime minusHours(long hours) {
        return plusHours(-hours);
    }

    public ZonedDateTime minusMinutes(long minutes) {
        return plusMinutes(-minutes);
    }

    public ZonedDateTime minusSeconds(long seconds) {
        return plusSeconds(-seconds);
    }

    public ZonedDateTime minusNanos(long nanos) {
        return plusNanos(-nanos);
    }

    public ZonedDateTime plus(TemporalAmount amount) {
        return (ZonedDateTime) amount.addTo(this);
    }

    public ZonedDateTime minus(TemporalAmount amount) {
        return (ZonedDateTime) amount.subtractFrom(this);
    }

    @Override
    public ZonedDateTime plus(long amount, TemporalUnit unit) {
        long per = Times.nanosOf(unit);
        if (per < 0 || per >= Times.NANOS_PER_DAY) {
            return moved(local.plus(amount, unit));
        }
        return ofInstant(toInstant().plus(amount, unit), zone);
    }

    @Override
    public ZonedDateTime minus(long amount, TemporalUnit unit) {
        return plus(-amount, unit);
    }

    @Override
    public long until(Temporal end, TemporalUnit unit) {
        ZonedDateTime other = ((ZonedDateTime) end).withZoneSameInstant(zone);
        long per = Times.nanosOf(unit);
        if (per < 0 || per >= Times.NANOS_PER_DAY) {
            return local.until(other.local, unit);
        }
        return Times.between(this, other, unit);
    }

    public ZonedDateTime truncatedTo(TemporalUnit unit) {
        return moved(local.truncatedTo(unit));
    }

    public String format(DateTimeFormatter formatter) {
        return formatter.format(this);
    }

    private int order(ChronoZonedDateTime<?> other) {
        long a = toEpochSecond();
        long b = other.toEpochSecond();
        if (a != b) {
            return a < b ? -1 : 1;
        }
        return getNano() - ((ZonedDateTime) other).getNano();
    }

    @Override
    public boolean isAfter(ChronoZonedDateTime<?> other) {
        return order(other) > 0;
    }

    @Override
    public boolean isBefore(ChronoZonedDateTime<?> other) {
        return order(other) < 0;
    }

    @Override
    public boolean isEqual(ChronoZonedDateTime<?> other) {
        return order(other) == 0;
    }

    @Override
    public int compareTo(ChronoZonedDateTime<?> other) {
        return order(other);
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof ZonedDateTime
                && ((ZonedDateTime) other).local.equals(local)
                && ((ZonedDateTime) other).offset.equals(offset)
                && ((ZonedDateTime) other).zone.equals(zone);
    }

    @Override
    public int hashCode() {
        return local.hashCode() ^ offset.hashCode() ^ zone.hashCode();
    }

    @Override
    public String toString() {
        String text = local.toString() + offset.getId();
        return zone instanceof ZoneOffset ? text : text + "[" + zone.getId() + "]";
    }
}
