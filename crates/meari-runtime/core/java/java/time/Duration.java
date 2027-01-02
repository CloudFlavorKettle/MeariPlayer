/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time;

import java.io.Serializable;
import java.time.temporal.ChronoUnit;
import java.time.temporal.Temporal;
import java.time.temporal.TemporalAmount;
import java.time.temporal.TemporalUnit;

/** 시간의 길이: 초와 나노초. */
public final class Duration implements TemporalAmount, Comparable<Duration>, Serializable {
    public static final Duration ZERO = new Duration(0, 0);

    private final long seconds;
    private final int nanos;

    private Duration(long seconds, int nanos) {
        this.seconds = seconds;
        this.nanos = nanos;
    }

    private static Duration make(long seconds, long nanoAdjustment) {
        long whole = seconds + Times.floorDiv(nanoAdjustment, Times.NANOS_PER_SECOND);
        int rest = (int) Times.floorMod(nanoAdjustment, Times.NANOS_PER_SECOND);
        return (whole | rest) == 0 ? ZERO : new Duration(whole, rest);
    }

    public static Duration ofDays(long days) {
        return make(days * 86400L, 0);
    }

    public static Duration ofHours(long hours) {
        return make(hours * 3600L, 0);
    }

    public static Duration ofMinutes(long minutes) {
        return make(minutes * 60L, 0);
    }

    public static Duration ofSeconds(long seconds) {
        return make(seconds, 0);
    }

    public static Duration ofSeconds(long seconds, long nanoAdjustment) {
        return make(seconds, nanoAdjustment);
    }

    public static Duration ofMillis(long millis) {
        return make(Times.floorDiv(millis, 1000), Times.floorMod(millis, 1000) * 1000000L);
    }

    public static Duration ofNanos(long nanos) {
        return make(0, nanos);
    }

    public static Duration of(long amount, TemporalUnit unit) {
        return ZERO.plus(amount, unit);
    }

    public static Duration between(Temporal start, Temporal end) {
        long[] a = Times.instantOf(start);
        long[] b = Times.instantOf(end);
        return make(b[0] - a[0], b[1] - a[1]);
    }

    public long getSeconds() {
        return seconds;
    }

    public int getNano() {
        return nanos;
    }

    public boolean isZero() {
        return (seconds | nanos) == 0;
    }

    public boolean isNegative() {
        return seconds < 0;
    }

    public Duration plus(Duration other) {
        return make(seconds + other.seconds, (long) nanos + other.nanos);
    }

    public Duration minus(Duration other) {
        return make(seconds - other.seconds, (long) nanos - other.nanos);
    }

    public Duration plus(long amount, TemporalUnit unit) {
        if (unit == ChronoUnit.DAYS) {
            return make(seconds + amount * 86400L, nanos);
        }
        long per = Times.nanosOf(unit);
        if (per < 0) {
            throw new DateTimeException("Unit must not have an estimated duration");
        }
        if (per >= Times.NANOS_PER_SECOND) {
            return make(seconds + amount * (per / Times.NANOS_PER_SECOND), nanos);
        }
        long total = amount * per;
        return make(seconds + total / Times.NANOS_PER_SECOND, nanos + total % Times.NANOS_PER_SECOND);
    }

    public Duration minus(long amount, TemporalUnit unit) {
        return plus(-amount, unit);
    }

    public Duration plusDays(long days) {
        return make(seconds + days * 86400L, nanos);
    }

    public Duration plusHours(long hours) {
        return make(seconds + hours * 3600L, nanos);
    }

    public Duration plusMinutes(long minutes) {
        return make(seconds + minutes * 60L, nanos);
    }

    public Duration plusSeconds(long more) {
        return make(seconds + more, nanos);
    }

    public Duration plusMillis(long millis) {
        return plus(ofMillis(millis));
    }

    public Duration plusNanos(long more) {
        return make(seconds, nanos + more);
    }

    public Duration minusDays(long days) {
        return plusDays(-days);
    }

    public Duration minusHours(long hours) {
        return plusHours(-hours);
    }

    public Duration minusMinutes(long minutes) {
        return plusMinutes(-minutes);
    }

    public Duration minusSeconds(long less) {
        return plusSeconds(-less);
    }

    public Duration minusMillis(long millis) {
        return plusMillis(-millis);
    }

    public Duration minusNanos(long less) {
        return plusNanos(-less);
    }

    public Duration multipliedBy(long by) {
        long high = seconds * by;
        long low = (long) nanos * by;
        return make(high + low / Times.NANOS_PER_SECOND, low % Times.NANOS_PER_SECOND);
    }

    public Duration dividedBy(long by) {
        if (by == 0) {
            throw new ArithmeticException("Cannot divide by zero");
        }
        long whole = seconds / by;
        long rest = seconds % by;
        return make(whole, (rest * Times.NANOS_PER_SECOND + nanos) / by);
    }

    public Duration negated() {
        return multipliedBy(-1);
    }

    public Duration abs() {
        return isNegative() ? negated() : this;
    }

    public Duration withSeconds(long newSeconds) {
        return make(newSeconds, nanos);
    }

    public Duration withNanos(int newNanos) {
        return make(seconds, newNanos);
    }

    public long toDays() {
        return seconds / 86400L;
    }

    public long toHours() {
        return seconds / 3600L;
    }

    public long toMinutes() {
        return seconds / 60L;
    }

    public long toSeconds() {
        return seconds;
    }

    public long toMillis() {
        return seconds * 1000L + nanos / 1000000;
    }

    public long toNanos() {
        return seconds * Times.NANOS_PER_SECOND + nanos;
    }

    public long toDaysPart() {
        return seconds / 86400L;
    }

    public int toHoursPart() {
        return (int) (toHours() % 24);
    }

    public int toMinutesPart() {
        return (int) (toMinutes() % 60);
    }

    public int toSecondsPart() {
        return (int) (seconds % 60);
    }

    public int toMillisPart() {
        return nanos / 1000000;
    }

    public int toNanosPart() {
        return nanos;
    }

    @Override
    public Temporal addTo(Temporal temporal) {
        Temporal out = temporal;
        if (seconds != 0) {
            out = out.plus(seconds, ChronoUnit.SECONDS);
        }
        if (nanos != 0) {
            out = out.plus(nanos, ChronoUnit.NANOS);
        }
        return out;
    }

    @Override
    public Temporal subtractFrom(Temporal temporal) {
        Temporal out = temporal;
        if (seconds != 0) {
            out = out.minus(seconds, ChronoUnit.SECONDS);
        }
        if (nanos != 0) {
            out = out.minus(nanos, ChronoUnit.NANOS);
        }
        return out;
    }

    @Override
    public int compareTo(Duration other) {
        if (seconds != other.seconds) {
            return seconds < other.seconds ? -1 : 1;
        }
        return nanos - other.nanos;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Duration
                && ((Duration) other).seconds == seconds
                && ((Duration) other).nanos == nanos;
    }

    @Override
    public int hashCode() {
        return (int) (seconds ^ (seconds >>> 32)) + 51 * nanos;
    }

    /** "PT8H6M12.345S" 꼴. */
    @Override
    public String toString() {
        if (isZero()) {
            return "PT0S";
        }
        long effective = seconds;
        if (seconds < 0 && nanos > 0) {
            effective++;
        }
        long hours = effective / 3600;
        int minutes = (int) ((effective % 3600) / 60);
        int secs = (int) (effective % 60);
        StringBuilder out = new StringBuilder("PT");
        if (hours != 0) {
            out.append(hours).append('H');
        }
        if (minutes != 0) {
            out.append(minutes).append('M');
        }
        if (secs == 0 && nanos == 0 && out.length() > 2) {
            return out.toString();
        }
        if (seconds < 0 && nanos > 0) {
            if (secs == 0) {
                out.append("-0");
            } else {
                out.append(secs);
            }
        } else {
            out.append(secs);
        }
        if (nanos > 0) {
            long shown = seconds < 0 ? 2 * Times.NANOS_PER_SECOND - nanos : nanos + Times.NANOS_PER_SECOND;
            String digits = Long.toString(shown).substring(1);
            int end = digits.length();
            while (end > 0 && digits.charAt(end - 1) == '0') {
                end--;
            }
            out.append('.').append(digits, 0, end);
        }
        return out.append('S').toString();
    }
}
