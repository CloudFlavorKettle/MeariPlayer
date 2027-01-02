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

/** 시간 줄 위의 한 점: 1970년 1월 1일(UTC)부터의 초와 나노초. */
public final class Instant implements Temporal, Comparable<Instant>, Serializable {
    public static final Instant EPOCH = new Instant(0, 0);

    private final long seconds;
    private final int nanos;

    private Instant(long seconds, int nanos) {
        this.seconds = seconds;
        this.nanos = nanos;
    }

    public static Instant now() {
        return ofEpochMilli(System.currentTimeMillis());
    }

    public static Instant now(Clock clock) {
        return clock.instant();
    }

    public static Instant ofEpochSecond(long epochSecond) {
        return new Instant(epochSecond, 0);
    }

    public static Instant ofEpochSecond(long epochSecond, long nanoAdjustment) {
        return new Instant(
                epochSecond + Times.floorDiv(nanoAdjustment, Times.NANOS_PER_SECOND),
                (int) Times.floorMod(nanoAdjustment, Times.NANOS_PER_SECOND));
    }

    public static Instant ofEpochMilli(long epochMilli) {
        return new Instant(
                Times.floorDiv(epochMilli, 1000), (int) Times.floorMod(epochMilli, 1000) * 1000000);
    }

    /** "2020-01-01T00:00:00Z" 꼴. */
    public static Instant parse(CharSequence text) {
        String s = text.toString();
        if (!s.endsWith("Z")) {
            throw new java.time.format.DateTimeParseException(
                    "Text '" + s + "' could not be parsed", s, 0);
        }
        LocalDateTime local = LocalDateTime.parse(s.substring(0, s.length() - 1));
        return ofEpochSecond(local.toEpochSecond(ZoneOffset.UTC), local.getNano());
    }

    public long getEpochSecond() {
        return seconds;
    }

    public int getNano() {
        return nanos;
    }

    public long toEpochMilli() {
        return seconds * 1000L + nanos / 1000000;
    }

    public Instant plusSeconds(long more) {
        return ofEpochSecond(seconds + more, nanos);
    }

    public Instant plusMillis(long millis) {
        return ofEpochSecond(seconds + millis / 1000, nanos + (millis % 1000) * 1000000L);
    }

    public Instant plusNanos(long more) {
        return ofEpochSecond(seconds + more / Times.NANOS_PER_SECOND, nanos + more % Times.NANOS_PER_SECOND);
    }

    public Instant minusSeconds(long less) {
        return plusSeconds(-less);
    }

    public Instant minusMillis(long millis) {
        return plusMillis(-millis);
    }

    public Instant minusNanos(long less) {
        return plusNanos(-less);
    }

    public Instant plus(TemporalAmount amount) {
        return (Instant) amount.addTo(this);
    }

    public Instant minus(TemporalAmount amount) {
        return (Instant) amount.subtractFrom(this);
    }

    @Override
    public Instant plus(long amount, TemporalUnit unit) {
        long per = Times.nanosOf(unit);
        if (per < 0 || unit == ChronoUnit.WEEKS) {
            throw new DateTimeException("Unsupported unit: " + unit);
        }
        if (per >= Times.NANOS_PER_SECOND) {
            return plusSeconds(amount * (per / Times.NANOS_PER_SECOND));
        }
        long total = amount * per;
        return ofEpochSecond(seconds + total / Times.NANOS_PER_SECOND, nanos + total % Times.NANOS_PER_SECOND);
    }

    @Override
    public Instant minus(long amount, TemporalUnit unit) {
        return plus(-amount, unit);
    }

    @Override
    public long until(Temporal end, TemporalUnit unit) {
        return Times.between(this, end, unit);
    }

    public Instant truncatedTo(TemporalUnit unit) {
        long per = Times.nanosOf(unit);
        if (per < 0 || per > Times.NANOS_PER_DAY) {
            throw new DateTimeException("Unit is too large to be used for truncation");
        }
        long ofDay = Times.floorMod(seconds, 86400) * Times.NANOS_PER_SECOND + nanos;
        return plusNanos(-(ofDay % per));
    }

    public ZonedDateTime atZone(ZoneId zone) {
        return ZonedDateTime.ofInstant(this, zone);
    }

    public boolean isAfter(Instant other) {
        return compareTo(other) > 0;
    }

    public boolean isBefore(Instant other) {
        return compareTo(other) < 0;
    }

    @Override
    public int compareTo(Instant other) {
        if (seconds != other.seconds) {
            return seconds < other.seconds ? -1 : 1;
        }
        return nanos - other.nanos;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Instant
                && ((Instant) other).seconds == seconds
                && ((Instant) other).nanos == nanos;
    }

    @Override
    public int hashCode() {
        return (int) (seconds ^ (seconds >>> 32)) + 51 * nanos;
    }

    @Override
    public String toString() {
        return LocalDateTime.ofEpochSecond(seconds, nanos, ZoneOffset.UTC).toString(true) + "Z";
    }
}
