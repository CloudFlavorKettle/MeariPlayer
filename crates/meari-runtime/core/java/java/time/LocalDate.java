/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time;

import java.io.Serializable;
import java.time.chrono.ChronoLocalDate;
import java.time.format.DateTimeFormatter;
import java.time.format.DateTimeParseException;
import java.time.temporal.ChronoUnit;
import java.time.temporal.Temporal;
import java.time.temporal.TemporalAmount;
import java.time.temporal.TemporalUnit;

/** 시간대 없는 날짜 (해, 달, 날). */
public final class LocalDate implements ChronoLocalDate, Serializable {
    public static final LocalDate MIN = new LocalDate(-999999999, 1, 1);
    public static final LocalDate MAX = new LocalDate(999999999, 12, 31);
    public static final LocalDate EPOCH = new LocalDate(1970, 1, 1);

    private final int year;
    private final int month;
    private final int day;

    private LocalDate(int year, int month, int day) {
        this.year = year;
        this.month = month;
        this.day = day;
    }

    public static LocalDate of(int year, int month, int dayOfMonth) {
        Times.check("MonthOfYear", month, 1, 12);
        Times.check("DayOfMonth", dayOfMonth, 1, 31);
        if (dayOfMonth > Times.monthLength(year, month)) {
            throw new DateTimeException(
                    "Invalid date '" + Month.of(month) + " " + dayOfMonth + "'");
        }
        return new LocalDate(year, month, dayOfMonth);
    }

    public static LocalDate of(int year, Month month, int dayOfMonth) {
        return of(year, month.getValue(), dayOfMonth);
    }

    public static LocalDate ofYearDay(int year, int dayOfYear) {
        Times.check("DayOfYear", dayOfYear, 1, Times.isLeap(year) ? 366 : 365);
        return ofEpochDay(Times.epochDay(year, 1, 1) + dayOfYear - 1);
    }

    public static LocalDate ofEpochDay(long epochDay) {
        long[] parts = Times.civil(epochDay);
        return new LocalDate((int) parts[0], (int) parts[1], (int) parts[2]);
    }

    public static LocalDate now() {
        return now(Clock.systemDefaultZone());
    }

    public static LocalDate now(ZoneId zone) {
        return now(Clock.system(zone));
    }

    public static LocalDate now(Clock clock) {
        return LocalDateTime.ofInstant(clock.instant(), clock.getZone()).toLocalDate();
    }

    /** "2020-01-31" 꼴. */
    public static LocalDate parse(CharSequence text) {
        String s = text.toString();
        try {
            int sign = s.startsWith("-") ? -1 : 1;
            String body = s.startsWith("-") || s.startsWith("+") ? s.substring(1) : s;
            String[] parts = body.split("-");
            if (parts.length != 3 || parts[1].length() != 2 || parts[2].length() != 2) {
                throw new DateTimeParseException("Text '" + s + "' could not be parsed", s, 0);
            }
            return of(
                    sign * Integer.parseInt(parts[0]),
                    Integer.parseInt(parts[1]),
                    Integer.parseInt(parts[2]));
        } catch (NumberFormatException e) {
            throw new DateTimeParseException("Text '" + s + "' could not be parsed", s, 0, e);
        }
    }

    public static LocalDate parse(CharSequence text, DateTimeFormatter formatter) {
        return formatter.parseDateTime(text).toLocalDate();
    }

    public int getYear() {
        return year;
    }

    public int getMonthValue() {
        return month;
    }

    public Month getMonth() {
        return Month.of(month);
    }

    public int getDayOfMonth() {
        return day;
    }

    public int getDayOfYear() {
        return (int) (toEpochDay() - Times.epochDay(year, 1, 1)) + 1;
    }

    public DayOfWeek getDayOfWeek() {
        // 1970년 1월 1일은 목요일이다.
        return DayOfWeek.of((int) Times.floorMod(toEpochDay() + 3, 7) + 1);
    }

    public boolean isLeapYear() {
        return Times.isLeap(year);
    }

    public int lengthOfMonth() {
        return Times.monthLength(year, month);
    }

    public int lengthOfYear() {
        return isLeapYear() ? 366 : 365;
    }

    @Override
    public long toEpochDay() {
        return Times.epochDay(year, month, day);
    }

    public LocalDate withYear(int newYear) {
        return clamp(newYear, month, day);
    }

    public LocalDate withMonth(int newMonth) {
        Times.check("MonthOfYear", newMonth, 1, 12);
        return clamp(year, newMonth, day);
    }

    public LocalDate withDayOfMonth(int newDay) {
        return of(year, month, newDay);
    }

    public LocalDate withDayOfYear(int dayOfYear) {
        return ofYearDay(year, dayOfYear);
    }

    private static LocalDate clamp(long year, int month, int day) {
        return new LocalDate((int) year, month, Math.min(day, Times.monthLength(year, month)));
    }

    public LocalDate plusDays(long days) {
        return days == 0 ? this : ofEpochDay(toEpochDay() + days);
    }

    public LocalDate plusWeeks(long weeks) {
        return plusDays(weeks * 7);
    }

    public LocalDate plusMonths(long months) {
        if (months == 0) {
            return this;
        }
        long total = year * 12L + (month - 1) + months;
        return clamp(Times.floorDiv(total, 12), (int) Times.floorMod(total, 12) + 1, day);
    }

    public LocalDate plusYears(long years) {
        return years == 0 ? this : clamp(year + years, month, day);
    }

    public LocalDate minusDays(long days) {
        return plusDays(-days);
    }

    public LocalDate minusWeeks(long weeks) {
        return plusWeeks(-weeks);
    }

    public LocalDate minusMonths(long months) {
        return plusMonths(-months);
    }

    public LocalDate minusYears(long years) {
        return plusYears(-years);
    }

    public LocalDate plus(TemporalAmount amount) {
        return (LocalDate) amount.addTo(this);
    }

    public LocalDate minus(TemporalAmount amount) {
        return (LocalDate) amount.subtractFrom(this);
    }

    @Override
    public LocalDate plus(long amount, TemporalUnit unit) {
        long months = Times.monthsOf(unit);
        if (months != 0) {
            return plusMonths(amount * months);
        }
        if (unit == ChronoUnit.DAYS) {
            return plusDays(amount);
        }
        if (unit == ChronoUnit.WEEKS) {
            return plusWeeks(amount);
        }
        throw new DateTimeException("Unsupported unit: " + unit);
    }

    @Override
    public LocalDate minus(long amount, TemporalUnit unit) {
        return plus(-amount, unit);
    }

    @Override
    public long until(Temporal end, TemporalUnit unit) {
        LocalDate other =
                end instanceof LocalDate
                        ? (LocalDate) end
                        : end instanceof LocalDateTime
                                ? ((LocalDateTime) end).toLocalDate()
                                : ((ZonedDateTime) end).toLocalDate();
        long months = Times.monthsOf(unit);
        if (months != 0) {
            long a = year * 12L + (month - 1);
            long b = other.year * 12L + (other.month - 1);
            long whole = ((b * 32 + other.day) - (a * 32 + day)) / 32;
            return whole / months;
        }
        long days = other.toEpochDay() - toEpochDay();
        if (unit == ChronoUnit.DAYS) {
            return days;
        }
        if (unit == ChronoUnit.WEEKS) {
            return days / 7;
        }
        throw new DateTimeException("Unsupported unit: " + unit);
    }

    public LocalDateTime atStartOfDay() {
        return LocalDateTime.of(this, LocalTime.MIDNIGHT);
    }

    public ZonedDateTime atStartOfDay(ZoneId zone) {
        return ZonedDateTime.of(atStartOfDay(), zone);
    }

    public LocalDateTime atTime(LocalTime time) {
        return LocalDateTime.of(this, time);
    }

    public LocalDateTime atTime(int hour, int minute) {
        return atTime(LocalTime.of(hour, minute));
    }

    public LocalDateTime atTime(int hour, int minute, int second) {
        return atTime(LocalTime.of(hour, minute, second));
    }

    public String format(DateTimeFormatter formatter) {
        return formatter.format(this);
    }

    @Override
    public boolean isAfter(ChronoLocalDate other) {
        return toEpochDay() > other.toEpochDay();
    }

    @Override
    public boolean isBefore(ChronoLocalDate other) {
        return toEpochDay() < other.toEpochDay();
    }

    @Override
    public boolean isEqual(ChronoLocalDate other) {
        return toEpochDay() == other.toEpochDay();
    }

    @Override
    public int compareTo(ChronoLocalDate other) {
        long a = toEpochDay();
        long b = other.toEpochDay();
        return a < b ? -1 : a > b ? 1 : 0;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof LocalDate && ((LocalDate) other).toEpochDay() == toEpochDay();
    }

    @Override
    public int hashCode() {
        return (year & 0xFFFFF800) ^ ((year << 11) + (month << 6) + day);
    }

    @Override
    public String toString() {
        String y = Math.abs(year) < 10000 ? Times.pad(year, 4) : (year > 0 ? "+" : "") + year;
        return y + "-" + Times.pad(month, 2) + "-" + Times.pad(day, 2);
    }
}
