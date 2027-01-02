/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time;

import java.time.temporal.TemporalAccessor;

/** UTC와의 차이가 정해진 시간대. */
public final class ZoneOffset extends ZoneId implements TemporalAccessor, Comparable<ZoneOffset> {
    public static final ZoneOffset UTC = new ZoneOffset(0);
    public static final ZoneOffset MIN = new ZoneOffset(-18 * 3600);
    public static final ZoneOffset MAX = new ZoneOffset(18 * 3600);

    private final int totalSeconds;

    private ZoneOffset(int totalSeconds) {
        this.totalSeconds = totalSeconds;
    }

    public static ZoneOffset ofTotalSeconds(int totalSeconds) {
        if (totalSeconds < -18 * 3600 || totalSeconds > 18 * 3600) {
            throw new DateTimeException("Zone offset not in valid range: -18:00 to +18:00");
        }
        return totalSeconds == 0 ? UTC : new ZoneOffset(totalSeconds);
    }

    public static ZoneOffset ofHours(int hours) {
        return ofTotalSeconds(hours * 3600);
    }

    public static ZoneOffset ofHoursMinutes(int hours, int minutes) {
        return ofTotalSeconds(hours * 3600 + minutes * 60);
    }

    public static ZoneOffset ofHoursMinutesSeconds(int hours, int minutes, int seconds) {
        return ofTotalSeconds(hours * 3600 + minutes * 60 + seconds);
    }

    /** "Z", "+9", "+09", "+09:00", "+0900", "+09:00:00" 꼴. */
    public static ZoneOffset of(String id) {
        if (id.equals("Z")) {
            return UTC;
        }
        try {
            int sign = id.charAt(0) == '-' ? -1 : 1;
            if (id.charAt(0) != '+' && id.charAt(0) != '-') {
                throw new DateTimeException("Invalid ID for ZoneOffset: " + id);
            }
            String digits = id.substring(1).replace(":", "");
            if (digits.length() == 1) {
                digits = "0" + digits;
            }
            if (digits.length() != 2 && digits.length() != 4 && digits.length() != 6) {
                throw new DateTimeException("Invalid ID for ZoneOffset: " + id);
            }
            int hours = Integer.parseInt(digits.substring(0, 2));
            int minutes = digits.length() >= 4 ? Integer.parseInt(digits.substring(2, 4)) : 0;
            int seconds = digits.length() >= 6 ? Integer.parseInt(digits.substring(4, 6)) : 0;
            return ofTotalSeconds(sign * (hours * 3600 + minutes * 60 + seconds));
        } catch (NumberFormatException e) {
            throw new DateTimeException("Invalid ID for ZoneOffset: " + id);
        } catch (StringIndexOutOfBoundsException e) {
            throw new DateTimeException("Invalid ID for ZoneOffset: " + id);
        }
    }

    public int getTotalSeconds() {
        return totalSeconds;
    }

    @Override
    public String getId() {
        if (totalSeconds == 0) {
            return "Z";
        }
        int abs = Math.abs(totalSeconds);
        StringBuilder out = new StringBuilder();
        out.append(totalSeconds < 0 ? '-' : '+');
        out.append(Times.pad(abs / 3600, 2)).append(':').append(Times.pad((abs / 60) % 60, 2));
        if (abs % 60 != 0) {
            out.append(':').append(Times.pad(abs % 60, 2));
        }
        return out.toString();
    }

    @Override
    int offsetAt(long epochSecond) {
        return totalSeconds;
    }

    @Override
    int offsetAtLocal(long localSecond) {
        return totalSeconds;
    }

    @Override
    public int compareTo(ZoneOffset other) {
        return other.totalSeconds - totalSeconds;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof ZoneOffset && ((ZoneOffset) other).totalSeconds == totalSeconds;
    }

    @Override
    public int hashCode() {
        return totalSeconds;
    }
}
