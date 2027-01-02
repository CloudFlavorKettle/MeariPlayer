/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.time;

import java.io.Serializable;
import java.util.TimeZone;

/**
 * 시간대. 메아리가 아는 시간대는 java.util.TimeZone이 아는 것과 같다: 이 컴퓨터의 시간대,
 * UTC·GMT, "+09:00" 꼴, 여름 시간이 없는 몇 곳의 이름. 모르는 이름은 폰과 달리 오류가 아니라
 * GMT가 된다.
 */
public abstract class ZoneId implements Serializable {
    ZoneId() {
    }

    public static ZoneId systemDefault() {
        return new ZoneRegion(TimeZone.getDefault());
    }

    public static ZoneId of(String id) {
        if (id == null) {
            throw new NullPointerException("zoneId");
        }
        if (id.equals("Z") || id.startsWith("+") || id.startsWith("-")) {
            return ZoneOffset.of(id);
        }
        if (id.equals("UTC") || id.equals("GMT") || id.equals("UT")) {
            return new ZoneRegion(id, TimeZone.getTimeZone("UTC"));
        }
        if (id.startsWith("UTC+") || id.startsWith("UTC-")) {
            return new ZoneRegion(id, TimeZone.getTimeZone("GMT" + id.substring(3)));
        }
        return new ZoneRegion(id, TimeZone.getTimeZone(id));
    }

    public abstract String getId();

    /** 그 시각(1970년부터의 초)에 UTC보다 몇 초 앞서는지. */
    abstract int offsetAt(long epochSecond);

    /** 그 시간대의 벽시계가 가리키는 초(UTC인 셈 치고 센 것)에 UTC보다 몇 초 앞서는지. */
    int offsetAtLocal(long localSecond) {
        int guess = offsetAt(localSecond);
        return offsetAt(localSecond - guess);
    }

    public ZoneId normalized() {
        return this;
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof ZoneId && ((ZoneId) other).getId().equals(getId());
    }

    @Override
    public int hashCode() {
        return getId().hashCode();
    }

    @Override
    public String toString() {
        return getId();
    }

    /** 이름으로 가리킨 시간대. */
    private static final class ZoneRegion extends ZoneId {
        private final String id;
        private final TimeZone zone;

        ZoneRegion(TimeZone zone) {
            this(zone.getID(), zone);
        }

        ZoneRegion(String id, TimeZone zone) {
            this.id = id;
            this.zone = zone;
        }

        @Override
        public String getId() {
            return id;
        }

        @Override
        int offsetAt(long epochSecond) {
            return zone.getOffset(epochSecond * 1000L) / 1000;
        }
    }
}
